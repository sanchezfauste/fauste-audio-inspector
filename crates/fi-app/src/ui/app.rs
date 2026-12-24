//! The window as a whole.

use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{Align, Key, Layout, Modifiers, RichText, Ui};
use egui_phosphor::regular as icon;
use fi_text::{Texts, Value};

use super::list::List;
use super::result::{self, Asked, Shown};
use super::spectrogram::Picture;
use super::theme;
use crate::session::{Session, TrackId, TrackState};

/// The levels that the colours of the spectrogram go over, in dBFS.
const LEVELS: (f32, f32) = (-120.0, 0.0);

pub struct InspectorApp {
    session: Session,
    texts: Texts,
    list: List,
    selected: Option<TrackId>,
    shown: Option<Shown>,
    picture: Picture,
    /// What the dialogs gave. They run in threads of their own.
    picked: (Sender<Vec<PathBuf>>, Receiver<Vec<PathBuf>>),
}

impl InspectorApp {
    /// `language` as `fi_text::choose` gives it.
    pub fn new(ctx: &egui::Context, language: &str) -> io::Result<Self> {
        let ctx = ctx.clone();
        Ok(Self {
            session: Session::new(None, move || ctx.request_repaint())?,
            texts: Texts::new(language),
            list: List::default(),
            selected: None,
            shown: None,
            picture: Picture::default(),
            picked: channel(),
        })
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
            let answer = dialog.add_filter(name, fi_decode::EXTENSIONS).pick_files();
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
                    self.selected = self.list.show(ui, &self.texts, &self.session, chosen);
                });
            let frame = egui::Frame::new().fill(theme::BG).inner_margin(16.0);
            if self.shown.as_ref().map(|shown| shown.id) == self.selected {
                egui::Panel::bottom("spectrogram")
                    .frame(egui::Frame::new().fill(theme::BG).inner_margin(12.0))
                    .resizable(true)
                    .default_size(320.0)
                    .size_range(160.0..=ui.available_height() * 0.7)
                    .show(ui, |ui| self.picture.show(ui, &self.texts, LEVELS));
            }
            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                let Some(track) = self.selected.and_then(|id| self.session.track(id)) else {
                    ui.label(self.text("app-choose"));
                    return;
                };
                let shown = self.shown.as_ref().filter(|shown| shown.id == track.id);
                let asked = egui::ScrollArea::vertical()
                    .id_salt(track.id)
                    .auto_shrink(false)
                    .show(ui, |ui| result::show(ui, &self.texts, track, shown));
                match asked.inner {
                    Some(Asked::Remove) => self.remove(track.id),
                    Some(Asked::See(evidence)) => self.picture.see(evidence),
                    None => {}
                }
            });
            let delete = ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Delete));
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
