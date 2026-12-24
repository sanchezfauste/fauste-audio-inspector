//! The loudness along a track, and its average spectrum.

use egui::{Align2, FontId, Pos2, Rect, Role, Sense, Shape, Stroke, Ui, WidgetInfo, pos2, vec2};
use fi_analysis::Report;
use fi_text::Texts;

use super::spectrogram::{readout, step};
use super::theme;

/// Room for the figures at the left and below.
const LEFT: f32 = 64.0;
const BELOW: f32 = 20.0;

/// The place of a drawing, and its scale of levels.
struct Frame {
    rect: Rect,
    low: f32,
    high: f32,
}

impl Frame {
    /// Takes all the room there is, and draws the levels at the left.
    fn new(ui: &mut Ui, words: &str, unit: &str, low: f32, high: f32) -> (Self, egui::Response) {
        let size = ui.available_size().max(vec2(160.0, 80.0));
        let (outer, _) = ui.allocate_exact_size(size, Sense::hover());
        let rect = Rect::from_min_max(outer.min + vec2(LEFT, 8.0), outer.max - vec2(8.0, BELOW));
        let response = ui.interact(rect, egui::Id::unique("graph"), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, words));
        let frame = Self { rect, low, high };
        let steps = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0];
        let marks = f64::from(rect.height()) / 28.0;
        let every = step(f64::from(high - low), marks, &steps) as f32;
        let mut level = (low / every).ceil() * every;
        while level <= high {
            let y = frame.y(level);
            let line = [pos2(rect.left(), y), pos2(rect.right(), y)];
            let stroke = Stroke::new(1.0, theme::NEUTRAL_900);
            ui.painter().line_segment(line, stroke);
            let label = format!("{level:.0} {unit}").replace('-', "−");
            note(ui, pos2(rect.left() - 6.0, y), Align2::RIGHT_CENTER, &label);
            level += every;
        }
        (frame, response)
    }

    fn y(&self, level: f32) -> f32 {
        let share = (level - self.low) / (self.high - self.low);
        self.rect.bottom() - share.clamp(0.0, 1.0) * self.rect.height()
    }
}

fn note(ui: &Ui, at: Pos2, align: Align2, text: &str) {
    let font = FontId::proportional(11.0);
    ui.painter().text(at, align, text, font, theme::NEUTRAL_400);
}

/// The loudness of each 3 seconds, and that of the whole as a line across.
pub fn loudness(ui: &mut Ui, texts: &Texts, report: &Report) {
    let mastering = &report.mastering;
    let curve = &mastering.curve;
    let known = || curve.iter().flatten().copied();
    let (Some(words), Some(whole)) = (texts.loudness_picture(report), mastering.loudness) else {
        ui.label(texts.get("app-picture-nothing", &[]));
        return;
    };
    let whole = whole.integrated;
    // A long fade would leave no room for the rest.
    let lowest = known().fold(whole, f32::min).max(whole - 25.0);
    let high = (known().fold(whole, f32::max) / 5.0).ceil() * 5.0;
    let low = ((lowest / 5.0).floor() * 5.0).min(high - 10.0);
    let (frame, response) = Frame::new(ui, &words, "LUFS", low, high);
    let rect = frame.rect;
    let seconds = curve.len() as f32;
    // The value of a second is that at its end.
    let x = |n: usize| rect.left() + (n + 1) as f32 / seconds * rect.width();
    let steps = [
        1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0, 1800.0, 3600.0, 7200.0,
        21_600.0, 86_400.0,
    ];
    let every = step(f64::from(seconds), f64::from(rect.width()) / 80.0, &steps);
    let mut time = 0.0;
    while time <= f64::from(seconds) {
        let at = rect.left() + (time as f32 / seconds) * rect.width();
        let words = texts.time(time, every);
        note(
            ui,
            pos2(at, rect.bottom() + 5.0),
            Align2::CENTER_TOP,
            &words,
        );
        time += every;
    }
    let stroke = Stroke::new(1.5, theme::ACCENT_300);
    // No more points than the screen has: the loudest of those that share one.
    let share = (curve.len() / (rect.width().max(1.0) as usize)).max(1);
    let mut line = Vec::new();
    for (n, values) in curve.chunks(share).enumerate() {
        let value = values.iter().flatten().copied().reduce(f32::max);
        match value {
            Some(value) => line.push(pos2(
                x((n * share + share / 2).min(curve.len() - 1)),
                frame.y(value),
            )),
            // Nothing is known there, as after a gap.
            None => {
                ui.painter()
                    .add(Shape::line(std::mem::take(&mut line), stroke));
            }
        }
    }
    ui.painter().add(Shape::line(line, stroke));
    let y = frame.y(whole);
    let across = [pos2(rect.left(), y), pos2(rect.right(), y)];
    let stroke = Stroke::new(1.0, theme::DOUBT);
    ui.painter()
        .extend(Shape::dashed_line(&across, stroke, 6.0, 4.0));
    let words = format!(
        "{}: {} LUFS",
        texts.get("app-whole-track", &[]),
        texts.decimal(whole, 1)
    );
    let font = FontId::proportional(11.0);
    let text = ui.painter().layout_no_wrap(words, font, theme::DOUBT);
    let corner = pos2(rect.right() - text.size().x - 4.0, y + 4.0);
    let behind = Rect::from_min_size(corner, text.size()).expand(3.0);
    ui.painter().rect_filled(behind, 2.0, theme::BG);
    ui.painter().galley(corner, text, theme::DOUBT);
    if let Some(at) = response.hover_pos() {
        let share = ((at.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let n = ((share * seconds) as usize).min(curve.len().saturating_sub(1));
        if let Some(Some(value)) = curve.get(n) {
            let time = texts.time(n as f64 + 1.0, 1.0);
            let words = format!("{time} · {} LUFS", texts.decimal(*value, 1));
            readout(ui, rect, at, &words);
        }
    }
}

/// The average level of each third of an octave.
pub fn spectrum(ui: &mut Ui, texts: &Texts, report: &Report) {
    let bands = &report.mastering.spectrum;
    let Some(words) = texts.spectrum_picture(report) else {
        ui.label(texts.get("app-picture-nothing", &[]));
        return;
    };
    let top = bands.iter().map(|band| band.db).fold(f32::MIN, f32::max);
    let high = (top / 10.0).ceil() * 10.0;
    let (frame, response) = Frame::new(ui, &words, "dB", high - 80.0, high);
    let rect = frame.rect;
    let width = rect.width() / bands.len() as f32;
    let hovered = response.hover_pos();
    let mut pointed = None;
    for (n, band) in bands.iter().enumerate() {
        let left = rect.left() + n as f32 * width;
        let bar = Rect::from_min_max(
            pos2(left + 1.0, frame.y(band.db)),
            pos2(left + width - 1.0, rect.bottom()),
        );
        let is_here = hovered.filter(|at| (left..left + width).contains(&at.x));
        pointed = pointed.or(is_here.map(|at| (at, band)));
        let color = if is_here.is_some() {
            theme::ACCENT_300
        } else {
            theme::ACCENT
        };
        ui.painter().rect_filled(bar, 1.0, color);
        // An octave apart, and 1 kHz among them.
        if n % 3 == 2 {
            let at = pos2(left + width / 2.0, rect.bottom() + 5.0);
            note(ui, at, Align2::CENTER_TOP, &texts.hz(band.hz));
        }
    }
    if let Some((at, band)) = pointed {
        let words = format!("{} · {} dB", texts.hz(band.hz), texts.decimal(band.db, 0));
        readout(ui, rect, at, &words);
    }
}
