//! The files added, by folder, each with its result.

use std::path::Path;

use egui::text::{LayoutJob, TextWrapping};
use egui::{Align2, FontFamily, FontId, Key, Modifiers, Role, Sense, Ui, WidgetInfo, vec2};
use fi_text::Texts;

use super::look::look;
use super::theme;
use crate::session::{Session, Track, TrackId};

const ROW: f32 = 42.0;

enum Row<'a> {
    Folder(&'a Path),
    Track(&'a Track),
}

/// The list keeps where it was scrolled to.
#[derive(Default)]
pub struct List {
    offset: f32,
    height: f32,
}

impl List {
    /// Shows the list, and gives the track that is chosen now.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        session: &Session,
        chosen: Option<TrackId>,
    ) -> Option<TrackId> {
        let mut rows: Vec<Row> = Vec::with_capacity(session.tracks().len() + 1);
        let mut folder = None;
        for track in session.tracks() {
            let parent = track.path.parent();
            if parent != folder {
                rows.extend(parent.map(Row::Folder));
                folder = parent;
            }
            rows.push(Row::Track(track));
        }
        let moved = ui.is_enabled().then(|| moved(ui, &rows, chosen)).flatten();
        let mut now = moved.or(chosen);
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut area = egui::ScrollArea::vertical().auto_shrink(false);
        if moved.is_some()
            && let Some(at) = position(&rows, moved)
        {
            // The row may not be drawn yet, so its place is worked out.
            let top = at as f32 * ROW;
            let lowest = (top + ROW - self.height).max(0.0);
            if self.offset > top || self.offset < lowest {
                area = area.vertical_scroll_offset(if self.offset > top { top } else { lowest });
            }
        }
        let output = area.show_rows(ui, ROW, rows.len(), |ui, seen| {
            for row in rows.get(seen).unwrap_or_default() {
                match row {
                    Row::Folder(path) => {
                        let album = session.album(path);
                        let words = album.and_then(|album| {
                            let said = texts.explain_album(album)?;
                            Some((said.headline, album.differs()))
                        });
                        show_folder(ui, path, words);
                    }
                    Row::Track(track) => {
                        let is_chosen = now == Some(track.id);
                        let response = show_track(ui, texts, track, is_chosen);
                        if moved == Some(track.id) {
                            response.request_focus();
                        }
                        if response.clicked() {
                            response.request_focus();
                            now = Some(track.id);
                        }
                    }
                }
            }
        });
        self.offset = output.state.clamped_offset().y;
        self.height = output.inner_rect.height();
        now
    }
}

fn position(rows: &[Row], chosen: Option<TrackId>) -> Option<usize> {
    let is_chosen = |row: &Row| matches!(row, Row::Track(track) if Some(track.id) == chosen);
    chosen.and_then(|_| rows.iter().position(is_chosen))
}

/// The track that the keys move to.
fn moved(ui: &Ui, rows: &[Row], chosen: Option<TrackId>) -> Option<TrackId> {
    let focus = ui.memory(|memory| memory.focused());
    let on_row = chosen.is_some_and(|id| focus == Some(row_id(id)));
    if focus.is_some() && !on_row {
        return None;
    }
    let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let mut tracks = rows.iter().filter_map(|row| match row {
        Row::Track(track) => Some(track.id),
        Row::Folder(_) => None,
    });
    if pressed(Key::Home) {
        tracks.next()
    } else if pressed(Key::End) {
        tracks.next_back()
    } else if pressed(Key::ArrowDown) {
        tracks.find(|id| chosen.is_none_or(|chosen| *id > chosen))
    } else if pressed(Key::ArrowUp) {
        tracks
            .take_while(|id| chosen.is_some_and(|chosen| *id < chosen))
            .last()
    } else {
        None
    }
}

fn row_id(track: TrackId) -> egui::Id {
    egui::Id::unique(("track", track))
}

/// The name of a folder, and what was found about it as a whole.
fn show_folder(ui: &mut Ui, path: &Path, album: Option<(String, bool)>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let name = path.file_name().map_or(path.as_os_str(), |name| name);
    let name = name.to_string_lossy().into_owned();
    let font = FontId::new(13.0, FontFamily::Name(theme::SEMIBOLD.into()));
    let width = rect.width() - 24.0;
    let mut label = name.clone();
    let mut up = 8.0;
    if let Some((words, differs)) = album {
        let color = if differs {
            theme::DOUBT
        } else {
            theme::NEUTRAL_400
        };
        let at = rect.left_bottom() + vec2(12.0, -5.0);
        line(ui, at, &words, FontId::proportional(12.0), color, width);
        label = format!("{name}. {words}");
        up = 21.0;
    }
    let at = rect.left_bottom() + vec2(12.0, -up);
    line(ui, at, &name, font, theme::NEUTRAL_400, width);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &label));
    response.on_hover_text(path.display().to_string());
}

fn show_track(ui: &mut Ui, texts: &Texts, track: &Track, chosen: bool) -> egui::Response {
    let size = vec2(ui.available_width(), ROW);
    let (_, rect) = ui.allocate_space(size);
    let response = ui.interact(rect, row_id(track.id), Sense::click());
    // The arrows move through the list, not to other parts of the window.
    if response.has_focus() {
        let filter = egui::EventFilter {
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    }
    let name = file_name(&track.path);
    let look = look(texts, &track.state);
    if chosen {
        ui.painter().rect_filled(rect, 0.0, theme::ACCENT_900);
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, theme::SURFACE);
    }
    if response.has_focus() {
        let stroke = egui::Stroke::new(1.0, theme::ACCENT_300);
        let inside = egui::StrokeKind::Inside;
        ui.painter().rect_stroke(rect, 0.0, stroke, inside);
    }
    let icons = FontId::new(18.0, FontFamily::Name(theme::ICONS_FILL.into()));
    let at = rect.left_center() + vec2(22.0, 0.0);
    ui.painter()
        .text(at, Align2::CENTER_CENTER, look.icon, icons, look.color);
    let width = rect.width() - 52.0;
    let at = rect.left_center() + vec2(42.0, -1.0);
    line(
        ui,
        at,
        &name,
        FontId::proportional(14.0),
        theme::TEXT,
        width,
    );
    let at = rect.left_bottom() + vec2(42.0, -5.0);
    line(
        ui,
        at,
        &look.words,
        FontId::proportional(12.0),
        look.color,
        width,
    );
    let label = format!("{name}. {}", look.words);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, &label));
    response
}

/// A line of text that ends in an ellipsis where the room does. `at` is its
/// left bottom corner.
fn line(ui: &Ui, at: egui::Pos2, text: &str, font: FontId, color: egui::Color32, width: f32) {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = TextWrapping::truncate_at_width(width.max(0.0));
    let galley = ui.painter().layout_job(job);
    let height = galley.size().y;
    ui.painter().galley(at - vec2(0.0, height), galley, color);
}

pub fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}
