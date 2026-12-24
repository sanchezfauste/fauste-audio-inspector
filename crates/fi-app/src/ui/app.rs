//! The window as a whole.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{Align, Key, Layout, Modifiers, RichText, Ui};
use egui_phosphor::regular as icon;
use fi_text::{Texts, Value, choose};

use super::dialogs;
use super::list::List;
use super::result::{self, Asked, Shown};
use super::spectrogram::Picture;
use super::theme;
use crate::paths;
use crate::session::{Session, TrackId, TrackState};
use crate::settings::{Problem, Saver, Settings};

#[derive(Clone, Copy, PartialEq)]
enum Dialog {
    Settings,
    About,
}

pub struct InspectorApp {
    session: Session,
    texts: Texts,
    settings: Settings,
    /// The setting that the session works with.
    threads: Option<usize>,
    saver: Option<Saver>,
    dialog: Option<Dialog>,
    /// Something that went wrong with the settings.
    problem: Option<String>,
    notices: Option<PathBuf>,
    list: List,
    selected: Option<TrackId>,
    shown: Option<Shown>,
    picture: Picture,
    /// What the dialogs gave. They run in threads of their own.
    picked: (Sender<Vec<PathBuf>>, Receiver<Vec<PathBuf>>),
}

impl InspectorApp {
    /// `file` is where the settings are kept, if they are.
    pub fn new(ctx: &egui::Context, settings: Settings, file: Option<PathBuf>) -> io::Result<Self> {
        let wake = || {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        };
        Ok(Self {
            session: Session::new(settings.threads, wake())?,
            texts: texts(&settings),
            saver: file.map(|file| Saver::new(file, wake())),
            threads: settings.threads,
            settings,
            dialog: None,
            problem: None,
            notices: paths::notices(),
            list: List::default(),
            selected: None,
            shown: None,
            picture: Picture::default(),
            picked: channel(),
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

    fn remove(&mut self, id: TrackId) {
        // The next one takes its place, so that several can go in a row.
        let ids = || self.session.tracks().iter().map(|track| track.id);
        let next = ids().find(|other| *other > id);
        self.selected = next.or_else(|| ids().take_while(|other| *other < id).last());
        self.session.remove(id);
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
                    }
                }
                ui.add_space(8.0);
                if busy {
                    if button(ui, icon::X, &self.text("app-cancel")).clicked() {
                        self.session.cancel();
                    }
                } else if progress.all > 0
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
            Some(Dialog::Settings) => {
                let before = self.settings.clone();
                let open = dialogs::settings(ctx, &self.texts, &mut self.settings);
                if self.settings.language != before.language {
                    self.texts = texts(&self.settings);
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
                    self.selected = self.list.show(ui, &self.texts, &self.session, chosen);
                });
            let frame = egui::Frame::new().fill(theme::BG).inner_margin(16.0);
            let chosen = self.selected.and_then(|id| self.session.track(id));
            let report = chosen.and_then(|track| match &track.state {
                TrackState::Done(report) => Some(Arc::clone(report)),
                _ => None,
            });
            if let Some(report) = report {
                egui::Panel::bottom("spectrogram")
                    .frame(egui::Frame::new().fill(theme::BG).inner_margin(12.0))
                    .resizable(true)
                    .default_size(320.0)
                    .size_range(160.0..=ui.available_height() * 0.7)
                    .show(ui, |ui| {
                        self.picture
                            .show(ui, &self.texts, &report, self.settings.range_db)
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
                let mastering = album.and_then(|album| self.texts.album_mastering(album));
                let album = album.and_then(|album| self.texts.explain_album(album));
                let asked = egui::ScrollArea::vertical()
                    .id_salt(track.id)
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let album = (album.as_ref(), mastering.as_deref());
                        result::show(ui, &self.texts, track, shown, album)
                    });
                match asked.inner {
                    Some(Asked::Remove) => self.remove(track.id),
                    Some(Asked::See(evidence)) => self.picture.see(evidence),
                    None => {}
                }
            });
            let delete = self.dialog.is_none()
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

fn texts(settings: &Settings) -> Texts {
    let system = sys_locale::get_locale();
    Texts::new(choose(settings.language.as_deref(), system.as_deref()))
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
