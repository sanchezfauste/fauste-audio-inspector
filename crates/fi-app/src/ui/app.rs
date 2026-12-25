//! The window as a whole.

use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use egui::{Align, Key, Layout, Modifiers, RichText, Ui};
use egui_phosphor::regular as icon;
use fi_listen::{Device, Sink};
use fi_text::{Texts, Value, choose};

use super::dialogs::{self, Stored};
use super::list::List;
use super::listen::Listening;
use super::result::{self, Asked, Save, Shown};
use super::spectrogram::Picture;
use super::theme;
use crate::cache::Cache;
use crate::export::{Export, Found};
use crate::library::Library;
use crate::paths;
use crate::session::{Session, TrackId, TrackState};
use crate::settings::{Problem, Saver, Settings};

#[derive(Clone, Copy, PartialEq)]
enum Dialog {
    Settings,
    About,
    Listen,
}

/// Where the application keeps its things, if it does.
#[derive(Debug, Clone, Default)]
pub struct Files {
    pub settings: Option<PathBuf>,
    pub list: Option<PathBuf>,
    /// A folder.
    pub cache: Option<PathBuf>,
}

/// How it goes with something that is being saved.
enum Saving {
    Working,
    Done(PathBuf),
    /// The reason, for the person.
    Failed(String),
}

/// Counts the files that are being written, to not end before they are.
#[derive(Clone, Default)]
struct Writing(Arc<(Mutex<usize>, Condvar)>);

/// A file that is being written.
struct Written(Writing);

/// How long a window that closes waits for them: a disk may never answer.
const LAST_WAIT: Duration = Duration::from_secs(60);

impl Writing {
    fn count(&self) -> MutexGuard<'_, usize> {
        self.0.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn start(&self) -> Written {
        *self.count() += 1;
        Written(self.clone())
    }

    /// Whether all of them were written in time.
    fn end(&self) -> bool {
        let is_busy = |count: &mut usize| *count > 0;
        let waited = self
            .0
            .1
            .wait_timeout_while(self.count(), LAST_WAIT, is_busy);
        !waited.unwrap_or_else(PoisonError::into_inner).1.timed_out()
    }
}

impl Drop for Written {
    fn drop(&mut self) {
        *self.0.count() -= 1;
        self.0.0.1.notify_all();
    }
}

impl Drop for InspectorApp {
    fn drop(&mut self) {
        if !self.writing.end() {
            tracing::warn!("closed before everything was saved");
        }
    }
}

pub struct InspectorApp {
    session: Session,
    texts: Texts,
    settings: Settings,
    /// The setting that the session works with.
    threads: Option<usize>,
    saver: Option<Saver<Settings>>,
    list_saver: Option<Saver<Library>>,
    /// The list as it was last saved.
    saved: Library,
    cache: Option<Cache>,
    stored: Stored,
    /// How much the results that are kept take.
    counted: (Sender<u64>, Receiver<u64>),
    dialog: Option<Dialog>,
    /// Only while its dialog is open.
    listening: Option<Listening>,
    /// Where it is heard.
    sink: Arc<dyn Sink>,
    /// Something that went wrong with the settings.
    problem: Option<String>,
    notices: Option<PathBuf>,
    list: List,
    selected: Option<TrackId>,
    shown: Option<Shown>,
    picture: Picture,
    /// What the dialogs gave. They run in threads of their own.
    picked: (Sender<Vec<PathBuf>>, Receiver<Vec<PathBuf>>),
    saving: Option<Saving>,
    exports: (Sender<Saving>, Receiver<Saving>),
    writing: Writing,
}

impl InspectorApp {
    pub fn new(ctx: &egui::Context, settings: Settings, files: Files) -> io::Result<Self> {
        let wake = || {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        };
        let cache = files.cache.map(Cache::new);
        let session = Session::new(settings.threads, wake())?;
        let mut session = session.with_cache(cache.clone());
        let kept = files.list.as_deref().filter(|_| settings.keep_list);
        let kept = kept.map(Library::load).unwrap_or_default();
        session.restore(kept.clone());
        Ok(Self {
            session,
            texts: texts_of(&settings),
            saver: files.settings.map(|file| Saver::new(file, wake())),
            list_saver: files.list.map(|file| Saver::new(file, wake())),
            saved: kept,
            cache,
            stored: Stored::Working,
            counted: channel(),
            threads: settings.threads,
            settings,
            dialog: None,
            listening: None,
            sink: Arc::new(Device),
            problem: None,
            notices: paths::notices(),
            list: List::default(),
            selected: None,
            shown: None,
            picture: Picture::default(),
            picked: channel(),
            saving: None,
            exports: channel(),
            writing: Writing::default(),
        })
    }

    /// Says that the settings of the last time could not be read.
    pub fn with_problem(mut self, problem: Option<Problem>) -> Self {
        // What was wrong is for the log: a parser says it in English.
        let text = |Problem(error)| {
            tracing::warn!(%error, "the settings could not be read");
            self.text("app-settings-unreadable")
        };
        self.problem = problem.map(text);
        self
    }

    /// Another place to hear what is compared.
    pub fn set_sink(&mut self, sink: Arc<dyn Sink>) {
        self.sink = sink;
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn session_mut(&mut self) -> &mut Session {
        &mut self.session
    }

    pub fn selected(&self) -> Option<TrackId> {
        self.selected
    }

    pub fn picture(&self) -> &Picture {
        &self.picture
    }

    fn text(&self, message: &str) -> String {
        self.texts.get(message, &[])
    }

    /// Takes in what other threads and the person have given.
    fn take_in(&mut self, ctx: &egui::Context) {
        while let Ok(paths) = self.picked.1.try_recv() {
            self.session.add(paths);
        }
        let dropped: Vec<PathBuf> = ctx.input(|input| {
            let files = input.raw.dropped_files.iter();
            files.map(|file| file.path().to_owned()).collect()
        });
        if !dropped.is_empty() {
            self.session.add(dropped);
        }
        self.session.update();
        if let Some(id) = self.session.arrived() {
            self.selected = Some(id);
            self.list.show_all();
        }
        self.save_list();
        if let Some(saving) = self.exports.1.try_iter().last() {
            self.saving = Some(saving);
        }
        if let Some(bytes) = self.counted.1.try_iter().last() {
            self.stored = Stored::Bytes(bytes);
        }
        if let Some(Err(error)) = self.list_saver.as_ref().and_then(Saver::result) {
            tracing::warn!(%error, "the list could not be saved");
        }
        if let Some(Err(error)) = self.saver.as_ref().and_then(Saver::result) {
            tracing::warn!(%error, "the settings could not be saved");
            let error = Value::Text(error.to_string());
            self.problem = Some(self.texts.get("app-settings-unsaved", &[("error", error)]));
        }
        if self.selected.is_none() {
            self.selected = self.session.tracks().first().map(|track| track.id);
        }
        let track = self.selected.and_then(|id| self.session.track(id));
        if self.shown.as_ref().map(|shown| shown.id) != self.selected {
            self.shown = None;
        }
        if self.shown.is_none() {
            self.shown = track.and_then(|track| Shown::new(&self.texts, track));
        }
        let analysed = track.filter(|track| matches!(track.state, TrackState::Done(_)));
        let track = analysed.map(|track| (track.id, track.path.as_path()));
        self.picture.choose(ctx, track);
        self.picture.update(ctx);
    }

    /// Asks for a place, and saves something there.
    fn save_as(&self, ctx: &egui::Context, export: Export) {
        let dialog = rfd::AsyncFileDialog::new()
            .set_file_name(export.name())
            .add_filter(export.ending().to_uppercase(), &[export.ending()]);
        // As in `pick`: made here, waited for in another thread.
        let answer = dialog.save_file();
        let saver = self.exporter(ctx, export);
        std::thread::spawn(move || {
            if let Some(place) = pollster::block_on(answer) {
                saver(place.path().to_owned());
            }
        });
    }

    /// Saves something at a place that the person chose.
    pub fn save(&mut self, ctx: &egui::Context, export: Export, place: PathBuf) {
        let saver = self.exporter(ctx, export);
        // From now on, and not from when the thread gets its turn.
        let written = self.writing.start();
        std::thread::spawn(move || {
            saver(place);
            drop(written);
        });
    }

    /// What saves something and says how it goes. It is for another thread.
    fn exporter(
        &self,
        ctx: &egui::Context,
        export: Export,
    ) -> impl FnOnce(PathBuf) + Send + 'static {
        let (sender, ctx) = (self.exports.0.clone(), ctx.clone());
        let language = language(&self.settings);
        let writing = self.writing.clone();
        move |place| {
            let _written = writing.start();
            let say = |news| {
                let _ = sender.send(news);
                ctx.request_repaint();
            };
            say(Saving::Working);
            let texts = Texts::new(language);
            let work = AssertUnwindSafe(|| export.save(&texts, &place));
            say(match catch_unwind(work) {
                Ok(Ok(place)) => Saving::Done(place),
                Ok(Err(error)) => {
                    // The window may be closed by now.
                    tracing::warn!(%error, "something could not be saved");
                    Saving::Failed(error)
                }
                Err(_) => Saving::Failed(texts.get("error-crashed", &[])),
            });
        }
    }

    /// How the last thing to be saved is going.
    fn saving(&mut self, ui: &mut Ui) {
        let Some(saving) = &self.saving else {
            return;
        };
        let (mark, words) = match saving {
            Saving::Working => (None, self.text("app-saving")),
            Saving::Done(place) => {
                let place = Value::Text(place.display().to_string());
                let words = self.texts.get("app-saved", &[("place", place)]);
                (Some(icon::CHECK), words)
            }
            Saving::Failed(error) => {
                let error = Value::Text(error.clone());
                let words = self.texts.get("app-not-saved", &[("error", error)]);
                (Some(icon::WARNING), words)
            }
        };
        let close = self.text("app-close");
        let frame = egui::Frame::new().fill(theme::SURFACE).inner_margin(10.0);
        let panel = egui::Panel::bottom("saving").frame(frame);
        let closed = panel.show(ui, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let closed = mark.is_some() && icon_button(ui, icon::X, &close);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    match mark {
                        Some(mark) => ui.label(mark),
                        None => ui.spinner(),
                    };
                    ui.add(egui::Label::new(&words).truncate())
                        .on_hover_text(&words);
                });
                closed
            })
            .inner
        });
        if closed.inner {
            self.saving = None;
        }
    }

    fn remove(&mut self, id: TrackId) {
        self.selected = self.list.neighbour(id);
        self.session.remove(id);
    }

    fn save_list(&mut self) {
        let Some(saver) = &self.list_saver else {
            return;
        };
        let empty = Library::default();
        let now = if self.settings.keep_list {
            self.session.library()
        } else {
            &empty
        };
        if self.saved != *now {
            self.saved = now.clone();
            saver.save(self.saved.clone());
        }
    }

    /// Counts what is kept, and deletes it first if it is to be forgotten.
    fn count_stored(&mut self, ctx: &egui::Context, forget: bool) {
        let Some(cache) = self.cache.clone() else {
            return;
        };
        self.stored = Stored::Working;
        let (sender, ctx) = (self.counted.0.clone(), ctx.clone());
        std::thread::spawn(move || {
            if forget && let Err(error) = cache.forget() {
                tracing::warn!(%error, "the results could not be deleted");
            }
            let _ = sender.send(cache.size());
            ctx.request_repaint();
        });
    }

    fn pick(&self, ctx: &egui::Context, folders: bool) {
        // macOS wants its dialogs made here; the wait is in another thread.
        let dialog = rfd::AsyncFileDialog::new();
        let (sender, ctx) = (self.picked.0.clone(), ctx.clone());
        let wait = move |files: Option<Vec<rfd::FileHandle>>| {
            let files = files.unwrap_or_default();
            let _ = sender.send(files.iter().map(|f| f.path().to_owned()).collect());
            ctx.request_repaint();
        };
        if folders {
            let answer = dialog.pick_folders();
            std::thread::spawn(move || wait(pollster::block_on(answer)));
        } else {
            let name = self.text("app-audio-files");
            let answer = dialog.add_filter(name, &extensions()).pick_files();
            std::thread::spawn(move || wait(pollster::block_on(answer)));
        }
    }

    fn bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (icon, message, folders) in [
                (icon::FILE_PLUS, "app-add-files", false),
                (icon::FOLDER_PLUS, "app-add-folder", true),
            ] {
                if button(ui, icon, &self.text(message)).clicked() {
                    self.pick(ui.ctx(), folders);
                }
            }
            let progress = self.session.progress();
            let busy = progress.listing || progress.done < progress.all;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for (icon, message, dialog) in [
                    (icon::GEAR, "app-settings", Dialog::Settings),
                    (icon::INFO, "app-about", Dialog::About),
                ] {
                    if icon_button(ui, icon, &self.text(message)) {
                        self.dialog = Some(dialog);
                        if dialog == Dialog::Settings {
                            self.count_stored(ui.ctx(), false);
                        }
                    }
                }
                ui.add_space(8.0);
                if busy {
                    if button(ui, icon::X, &self.text("app-cancel")).clicked() {
                        self.session.cancel();
                    }
                } else if !(self.session.tracks().is_empty()
                    && self.session.library().added.is_empty())
                    && button(ui, icon::BROOM, &self.text("app-clear")).clicked()
                {
                    self.session.clear();
                    self.selected = None;
                }
                if progress.all > 0 {
                    let counts = [
                        ("done", Value::Count(progress.done as u64)),
                        ("all", Value::Count(progress.all as u64)),
                    ];
                    ui.label(self.texts.get("app-progress", &counts));
                }
                if progress.listing {
                    ui.label(self.text("app-listing"));
                }
                if busy {
                    ui.spinner();
                }
            });
        });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let open = match self.dialog {
            None => return,
            Some(Dialog::About) => dialogs::about(ctx, &self.texts, self.notices.as_deref()),
            Some(Dialog::Listen) => {
                let listening = self.listening.as_mut();
                listening.is_some_and(|listening| listening.show(ctx, &self.texts, &self.sink))
            }
            Some(Dialog::Settings) => {
                let before = self.settings.clone();
                let stored = self.cache.as_ref().map(|_| &self.stored);
                let answer = dialogs::settings(ctx, &self.texts, &mut self.settings, stored);
                let open = answer.is_open;
                if answer.forget {
                    self.count_stored(ctx, true);
                }
                if self.settings.language != before.language {
                    self.texts = texts_of(&self.settings);
                    self.shown = None;
                }
                if !open {
                    self.keep_settings();
                }
                open
            }
        };
        if !open {
            self.dialog = None;
            self.listening = None;
        }
    }

    /// Puts the settings to use and saves them.
    fn keep_settings(&mut self) {
        if self.settings.threads != self.threads
            && let Err(error) = self.session.set_threads(self.settings.threads)
        {
            tracing::warn!(%error, "the threads could not be changed");
        }
        self.threads = self.settings.threads;
        self.problem = None;
        if let Some(saver) = &self.saver {
            saver.save(self.settings.clone());
        }
    }

    fn empty(&self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.32);
            let sound = RichText::new(icon::WAVEFORM).size(56.0);
            ui.label(sound.color(theme::ACCENT));
            ui.label(RichText::new(self.text("app-empty-title")).size(22.0));
            ui.label(RichText::new(self.text("app-empty-text")).color(theme::NEUTRAL_400));
        });
    }
}

impl eframe::App for InspectorApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.take_in(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let frame = egui::Frame::new().fill(theme::SURFACE).inner_margin(10.0);
        egui::Panel::top("bar")
            .frame(frame)
            .show(ui, |ui| self.bar(ui));
        if let Some(problem) = &self.problem {
            let frame = egui::Frame::new().fill(theme::SURFACE).inner_margin(10.0);
            egui::Panel::bottom("problem").frame(frame).show(ui, |ui| {
                ui.label(format!("{}  {problem}", icon::WARNING));
            });
        }
        self.saving(ui);
        self.dialogs(&ui.ctx().clone());
        if self.session.tracks().is_empty() {
            egui::CentralPanel::default().show(ui, |ui| self.empty(ui));
        } else {
            let side = egui::Frame::new().fill(theme::BG);
            egui::Panel::left("list")
                .frame(side)
                .resizable(true)
                .default_size(300.0)
                .size_range(180.0..=520.0)
                .show(ui, |ui| {
                    let chosen = self.selected;
                    if self.dialog.is_some() {
                        ui.disable();
                    }
                    let margin = egui::Frame::new().inner_margin(8.0);
                    margin.show(ui, |ui| self.list.finder(ui, &self.texts, &self.session));
                    self.selected = self.list.show(ui, &self.texts, &self.session, chosen);
                });
            let frame = egui::Frame::new().fill(theme::BG).inner_margin(16.0);
            let chosen = self.selected.and_then(|id| self.session.track(id));
            let report = chosen.and_then(|track| match &track.state {
                TrackState::Done(report) => Some(Arc::clone(report)),
                _ => None,
            });
            if let Some(report) = &report {
                egui::Panel::bottom("spectrogram")
                    .frame(egui::Frame::new().fill(theme::BG).inner_margin(12.0))
                    .resizable(true)
                    .default_size(320.0)
                    .size_range(160.0..=ui.available_height() * 0.7)
                    .show(ui, |ui| {
                        self.picture
                            .show(ui, &self.texts, report, self.settings.range_db)
                    });
            }
            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                let Some(track) = self.selected.and_then(|id| self.session.track(id)) else {
                    ui.label(self.text("app-choose"));
                    return;
                };
                let shown = self.shown.as_ref().filter(|shown| shown.id == track.id);
                let folder = track.path.parent();
                let album = folder.and_then(|folder| self.session.album(folder));
                let whole = album.cloned();
                let mastering = album.and_then(|album| self.texts.album_mastering(album));
                let album = album.and_then(|album| self.texts.explain_album(album));
                let asked = egui::ScrollArea::vertical()
                    .id_salt(track.id)
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let album = (album.as_ref(), mastering.as_deref());
                        result::show(ui, &self.texts, track, shown, album, whole.is_some())
                    });
                match asked.inner {
                    Some(Asked::Remove) => self.remove(track.id),
                    Some(Asked::See(evidence)) => self.picture.see(evidence),
                    Some(Asked::Again) => {
                        self.session.analyze_again(track.id);
                        self.shown = None;
                    }
                    Some(Asked::Save(save)) => {
                        let levels = self.settings.range_db;
                        let export = match (save, Found::of(track), whole) {
                            (Save::Track, Some(found), album) => Export::Track(found, album),
                            (Save::Album, _, Some(album)) => Export::Album(album),
                            (Save::Picture, Some(found), _) => Export::Picture(found, levels),
                            _ => return,
                        };
                        self.save_as(ui.ctx(), export);
                    }
                    Some(Asked::Listen) => {
                        self.listening = Listening::new(&self.session, track.id);
                        self.dialog = self.listening.as_ref().map(|_| Dialog::Listen);
                    }
                    None => {}
                }
            });
            let is_writing = ui.ctx().text_edit_focused();
            let delete = self.dialog.is_none()
                && !is_writing
                && !egui::Popup::is_any_open(ui.ctx())
                && self.selected.is_some_and(|id| self.list.has(id))
                && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Delete));
            if let Some(id) = self.selected.filter(|_| delete) {
                self.remove(id);
            }
        }
        if ui.input(|input| !input.raw.hovered_files.is_empty()) {
            let rect = ui.ctx().content_rect();
            let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop"));
            let painter = ui.ctx().layer_painter(layer);
            painter.rect_filled(rect, 0.0, theme::BG.gamma_multiply(0.85));
            let font = egui::FontId::proportional(26.0);
            let words = self.text("app-drop");
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                words,
                font,
                theme::TEXT,
            );
        }
        // The selection may have changed: its texts are written in the next
        // frame.
        if self.shown.as_ref().map(|shown| shown.id) != self.selected {
            ui.ctx().request_repaint();
        }
    }
}

/// The extensions for the file dialog, also in capitals: on Linux it tells
/// them apart.
fn extensions() -> Vec<String> {
    let lower = fi_decode::EXTENSIONS.iter().map(|name| (*name).to_owned());
    let upper = fi_decode::EXTENSIONS.iter().map(|name| name.to_uppercase());
    lower.chain(upper).collect()
}

fn language(settings: &Settings) -> &'static str {
    let system = sys_locale::get_locale();
    choose(settings.language.as_deref(), system.as_deref())
}

/// What the program says, in the language of these settings.
pub fn texts_of(settings: &Settings) -> Texts {
    Texts::new(language(settings))
}

/// A button with an icon, which a screen reader names by its words alone.
fn button(ui: &mut Ui, icon: &str, words: &str) -> egui::Response {
    let response = ui.button(format!("{icon}  {words}"));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
    response
}

/// A button that is only an icon, with its words on hover and for screen
/// readers.
pub fn icon_button(ui: &mut Ui, icon: &str, words: &str) -> bool {
    let response = ui.button(icon).on_hover_text(words);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
    response.clicked()
}

/// Names a control for screen readers.
pub fn name(response: &egui::Response, words: &str) {
    let label = words.to_owned();
    let ctx = &response.ctx;
    ctx.accesskit_node_builder(response.id, |node| node.set_label(label));
}
