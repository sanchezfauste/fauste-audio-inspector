//! The settings and About.

use std::path::{Path, PathBuf};

use egui::{Context, FontFamily, Id, RichText, Ui};
use fi_analysis::Spectrogram;
use fi_text::{LOCALES, Texts, Value};

use super::app::name as control;
use super::theme;
use crate::settings::{LEAST_RANGE, Settings};

/// The attribution that the licence asks for (`NOTICE`). Never translated.
const ATTRIBUTION: &str = "Fauste Audio Inspector by Marc Sánchez Fauste";
const PROJECT: &str = "https://github.com/sanchezfauste/fauste-audio-inspector";
const LICENCE: &str = "https://www.gnu.org/licenses/gpl-3.0.html";
const INTER: &str = include_str!("../../assets/fonts/OFL.txt");
const PHOSPHOR: &str = include_str!("../../assets/licenses/Phosphor-MIT.txt");

/// Shows a dialog over the window; false when it was closed. A click beside it
/// closes it too, unless it holds something to lose (`is_light` is false).
pub fn dialog(
    ctx: &Context,
    texts: &Texts,
    title: &str,
    is_light: bool,
    add: impl FnOnce(&mut Ui),
) -> bool {
    let frame = egui::Frame::new().fill(theme::SURFACE).inner_margin(20.0);
    let mut open = true;
    let modal = egui::Modal::new(Id::unique(title))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(480.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            let title = RichText::new(texts.get(title, &[])).size(18.0);
            ui.label(title.family(FontFamily::Name(theme::SEMIBOLD.into())));
            egui::ScrollArea::vertical()
                .max_height((ctx.content_rect().height() - 180.0).max(160.0))
                .show(ui, add);
            ui.add_space(8.0);
            open = !ui.button(texts.get("app-close", &[])).clicked();
        });
    open && !(is_light && modal.should_close())
}

/// What is known of the results that are kept, when they are.
pub enum Stored {
    /// Being counted, or deleted.
    Working,
    Bytes(u64),
}

/// What was asked for in the settings.
pub struct SettingsAnswer {
    pub is_open: bool,
    pub forget: bool,
}

pub fn settings(
    ctx: &Context,
    texts: &Texts,
    settings: &mut Settings,
    stored: Option<&Stored>,
) -> SettingsAnswer {
    let mut forget = false;
    let is_open = settings_dialog(ctx, texts, settings, stored, &mut forget);
    SettingsAnswer { is_open, forget }
}

fn settings_dialog(
    ctx: &Context,
    texts: &Texts,
    settings: &mut Settings,
    stored: Option<&Stored>,
    forget: &mut bool,
) -> bool {
    dialog(ctx, texts, "app-settings", true, |ui| {
        let grid = egui::Grid::new("settings").num_columns(2);
        grid.spacing([24.0, 12.0]).show(ui, |ui| {
            ui.label(texts.get("app-language", &[]));
            let name = |tag: Option<&str>| {
                let known = LOCALES.iter().find(|locale| Some(locale.tag) == tag);
                let system = || texts.get("app-language-system", &[]);
                known.map_or_else(system, |locale| locale.name.to_owned())
            };
            let choice = egui::ComboBox::from_id_salt("language")
                .selected_text(name(settings.language.as_deref()))
                .show_ui(ui, |ui| {
                    let tags = LOCALES.iter().map(|locale| Some(locale.tag.to_owned()));
                    for tag in std::iter::once(None).chain(tags) {
                        let name = name(tag.as_deref());
                        ui.selectable_value(&mut settings.language, tag, name);
                    }
                });
            control(&choice.response, &texts.get("app-language", &[]));
            ui.end_row();

            let threads = ui.label(texts.get("app-threads", &[]));
            threads.on_hover_text(texts.get("app-threads-help", &[]));
            ui.horizontal(|ui| {
                let mut automatic = settings.threads.is_none();
                let cores = std::thread::available_parallelism().map_or(1, usize::from);
                if ui
                    .checkbox(&mut automatic, texts.get("app-threads-automatic", &[]))
                    .changed()
                {
                    settings.threads = (!automatic).then_some((cores - 1).max(1));
                }
                if let Some(threads) = &mut settings.threads {
                    let slider = ui.add(egui::Slider::new(threads, 1..=cores.max(*threads)));
                    control(&slider, &texts.get("app-threads", &[]));
                }
            });
            ui.end_row();

            ui.label(texts.get("app-range-low", &[]));
            let (low, high) = &mut settings.range_db;
            let slider = egui::Slider::new(low, Spectrogram::LOWEST.ceil()..=*high - LEAST_RANGE);
            let slider = ui.add(slider.step_by(1.0).fixed_decimals(0).suffix(" dBFS"));
            control(&slider, &texts.get("app-range-low", &[]));
            ui.end_row();
            ui.label(texts.get("app-range-high", &[]));
            let slider = egui::Slider::new(high, *low + LEAST_RANGE..=0.0);
            let slider = ui.add(slider.step_by(1.0).fixed_decimals(0).suffix(" dBFS"));
            control(&slider, &texts.get("app-range-high", &[]));
            ui.end_row();
            if let Some(stored) = stored {
                let label = ui.label(texts.get("app-stored", &[]));
                label.on_hover_text(texts.get("app-stored-help", &[]));
                match stored {
                    Stored::Working => {
                        ui.spinner();
                    }
                    Stored::Bytes(0) => {
                        ui.label(texts.get("app-stored-none", &[]));
                    }
                    Stored::Bytes(bytes) => {
                        let mb = [("mb", Value::Count(bytes.div_ceil(1_000_000)))];
                        *forget = ui.button(texts.get("app-stored-forget", &mb)).clicked();
                    }
                }
                ui.end_row();
            }
        });
        let keep = texts.get("app-keep-list", &[]);
        ui.checkbox(&mut settings.keep_list, keep)
            .on_hover_text(texts.get("app-keep-list-help", &[]));
    })
}

pub fn about(ctx: &Context, texts: &Texts, notices: Option<&Path>) -> bool {
    dialog(ctx, texts, "app-about", true, |ui| {
        let version = Value::Text(env!("CARGO_PKG_VERSION").to_owned());
        ui.label(texts.get("app-version", &[("version", version)]));
        ui.label(RichText::new(ATTRIBUTION).size(15.0));
        link(ui, PROJECT, PROJECT);
        ui.horizontal(|ui| {
            ui.label(texts.get("app-licence", &[]));
            link(ui, "GPL-3.0-or-later", LICENCE);
        });
        ui.label(texts.get("app-disclaimer-evidence", &[]));
        ui.label(texts.get("app-disclaimer", &[]));
        ui.label(RichText::new(texts.get("app-notices", &[])).color(theme::NEUTRAL_400));
        for (name, text) in [("Inter", INTER), ("Phosphor Icons", PHOSPHOR)] {
            ui.collapsing(name, |ui| ui.monospace(text));
        }
        if let Some(file) = notices
            && ui.button(texts.get("app-notices-open", &[])).clicked()
        {
            open(file.to_owned());
        }
    })
}

/// A link that the browser of the system opens.
fn link(ui: &mut Ui, words: &str, address: &str) {
    if ui.link(words).on_hover_text(address).clicked() {
        open(PathBuf::from(address));
    }
}

fn open(what: PathBuf) {
    std::thread::spawn(move || {
        if let Err(error) = open::that_detached(&what) {
            tracing::warn!(%error, what = %what.display(), "could not be opened");
        }
    });
}
