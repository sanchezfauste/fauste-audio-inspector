//! The result of one track, explained.

use egui::{FontFamily, RichText, Sense, Ui};
use fi_text::{AlbumExplanation, Evidence, Explanation, Texts};

use super::app::icon_button;
use super::list::file_name;
use super::look::look;
use super::theme;
use crate::session::{Track, TrackId, TrackState};

/// The texts of the result on show, written once.
pub struct Shown {
    pub id: TrackId,
    pub explanation: Explanation,
    integrity: String,
    format: String,
    figures: Vec<(String, String)>,
}

impl Shown {
    pub fn new(texts: &Texts, track: &Track) -> Option<Self> {
        let TrackState::Done(report) = &track.state else {
            return None;
        };
        Some(Self {
            id: track.id,
            explanation: texts.explain(report),
            integrity: texts.integrity_line(report, track.is_kept),
            format: texts.format(&report.info),
            figures: texts.figures(report),
        })
    }
}

/// What the person asked for.
pub enum Asked {
    Remove,
    /// To see this evidence.
    See(Evidence),
    /// To analyse it again.
    Again,
    Save(Save),
    /// To compare it by ear.
    Listen,
}

/// What can be saved.
#[derive(Clone, Copy)]
pub enum Save {
    Track,
    Album,
    Picture,
}

/// The button with what can be saved.
fn saves(ui: &mut Ui, texts: &Texts, is_album: bool) -> Option<Save> {
    let words = texts.get("app-save", &[]);
    let icon = egui_phosphor::regular::FLOPPY_DISK;
    let button = ui.menu_button(icon, |ui| {
        let mut chosen = None;
        for (save, message) in [
            (Save::Track, "app-save-track"),
            (Save::Album, "app-save-album"),
            (Save::Picture, "app-save-picture"),
        ] {
            let can = is_album || !matches!(save, Save::Album);
            if can && ui.button(texts.get(message, &[])).clicked() {
                chosen = Some(save);
                ui.close();
            }
        }
        chosen
    });
    let response = button.response.on_hover_text(&words);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &words));
    button.inner.flatten()
}

pub fn show(
    ui: &mut Ui,
    texts: &Texts,
    track: &Track,
    shown: Option<&Shown>,
    (album, album_mastering): (Option<&AlbumExplanation>, Option<&str>),
    is_album: bool,
) -> Option<Asked> {
    let mut asked = None;
    let look = look(texts, &track.state);
    ui.horizontal(|ui| {
        // The button first, from the right, so that a long name cannot push
        // it out of the window.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let remove = ui.button(egui_phosphor::regular::TRASH).on_hover_text(
                texts.get("app-remove", &[]) + ". " + &texts.get("app-remove-help", &[]),
            );
            let label = texts.get("app-remove", &[]);
            remove.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
            if remove.clicked() {
                asked = Some(Asked::Remove);
            }
            let again = egui_phosphor::regular::ARROW_CLOCKWISE;
            if !matches!(track.state, TrackState::Waiting)
                && icon_button(ui, again, &texts.get("app-again", &[]))
            {
                asked = Some(Asked::Again);
            }
            if shown.is_some()
                && let Some(save) = saves(ui, texts, is_album)
            {
                asked = Some(Asked::Save(save));
            }
            let ear = egui_phosphor::regular::EAR;
            if shown.is_some() && icon_button(ui, ear, &texts.get("app-listen", &[])) {
                asked = Some(Asked::Listen);
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let name = RichText::new(file_name(&track.path)).size(18.0);
                let name = name.family(FontFamily::Name(theme::SEMIBOLD.into()));
                ui.add(egui::Label::new(name).truncate())
                    .on_hover_text(track.path.display().to_string());
            });
        });
    });
    if let Some(shown) = shown {
        ui.label(RichText::new(&shown.format).color(theme::NEUTRAL_400));
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let icon = RichText::new(look.icon).size(28.0).color(look.color);
        ui.label(icon.family(FontFamily::Name(theme::ICONS_FILL.into())));
        let words = RichText::new(&look.words).size(22.0).color(look.color);
        ui.label(words.family(FontFamily::Name(theme::SEMIBOLD.into())));
    });
    ui.add_space(6.0);
    let Some(shown) = shown else {
        let text = match &track.state {
            TrackState::NotOpened(error) => texts.error(error),
            TrackState::Crashed => texts.get("error-crashed", &[]),
            TrackState::Cancelled => texts.get("app-cancelled-text", &[]),
            TrackState::Waiting | TrackState::Done(_) => texts.get("app-waiting-text", &[]),
        };
        ui.label(text);
        return asked;
    };
    let explanation = &shown.explanation;
    for line in &explanation.summary {
        sentence(ui, texts, line);
    }
    ui.label(RichText::new(&shown.integrity).color(theme::NEUTRAL_400));
    ui.add_space(8.0);
    for (heading, found) in [
        ("heading-why", &explanation.evidence),
        ("heading-listen", &explanation.listen),
        ("heading-mastering", &explanation.mastering),
    ] {
        if !found.is_empty() {
            part(ui, texts, heading, true, |ui| {
                for evidence in found {
                    if place(ui, texts, evidence) {
                        asked = Some(Asked::See(evidence.clone()));
                    }
                }
            });
        }
    }
    if album.is_some() || album_mastering.is_some() {
        part(ui, texts, "heading-album", true, |ui| {
            if let Some(album) = album {
                let title = RichText::new(&album.headline);
                ui.label(title.family(FontFamily::Name(theme::SEMIBOLD.into())));
            }
            let said = album
                .into_iter()
                .flat_map(|a| a.lines.iter().chain(&a.notes));
            for line in said.map(String::as_str).chain(album_mastering) {
                sentence(ui, texts, line);
                ui.add_space(4.0);
            }
        });
    }
    for (heading, lines) in [
        ("heading-alternatives", &explanation.alternatives),
        ("heading-advice", &explanation.advice),
        ("heading-limits", &explanation.limits),
        ("heading-calibration", &explanation.calibration),
    ] {
        if !lines.is_empty() {
            part(ui, texts, heading, false, |ui| {
                for line in lines {
                    sentence(ui, texts, line);
                    ui.add_space(4.0);
                }
            });
        }
    }
    part(ui, texts, "heading-figures", false, |ui| {
        egui::Grid::new("figures").num_columns(2).show(ui, |ui| {
            for (name, value) in &shown.figures {
                ui.label(RichText::new(name).color(theme::NEUTRAL_400));
                ui.label(value);
                ui.end_row();
            }
        });
    });
    asked
}

/// A sentence about places in the track. Gives whether to show them.
fn place(ui: &mut Ui, texts: &Texts, evidence: &Evidence) -> bool {
    sentence(ui, texts, &evidence.text);
    let mut is_asked = false;
    if !evidence.ranges.is_empty() {
        let show = texts.get("app-show", &[]);
        let see = ui
            .button(&show)
            .on_hover_text(texts.get("app-show-help", &[]));
        is_asked = see.clicked();
        // Several buttons with one name are the same to a screen reader.
        let label = format!("{show}: {}", evidence.text);
        see.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    }
    ui.add_space(6.0);
    is_asked
}

/// A part that can be folded.
fn part(ui: &mut Ui, texts: &Texts, heading: &str, open: bool, add: impl FnOnce(&mut Ui)) {
    let title = RichText::new(texts.get(heading, &[])).size(15.0);
    let title = title.family(FontFamily::Name(theme::MEDIUM.into()));
    egui::CollapsingHeader::new(title)
        .id_salt(heading)
        .default_open(open)
        .show(ui, add);
}

/// A sentence whose technical terms explain themselves, on hover and with
/// the keyboard.
pub fn sentence(ui: &mut Ui, texts: &Texts, text: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for piece in texts.terms(text) {
            let Some(help) = piece.help else {
                ui.label(piece.text);
                continue;
            };
            let term = RichText::new(piece.text)
                .underline()
                .color(theme::ACCENT_300);
            let label = egui::Label::new(term).sense(Sense::focusable_noninteractive());
            let response = ui.add(label);
            if response.has_focus() {
                response.show_tooltip_text(&help);
            } else {
                response.on_hover_text(help);
            }
        }
    });
}
