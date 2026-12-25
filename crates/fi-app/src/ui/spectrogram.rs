//! The pictures of the chosen track: its spectrogram, and the graphs of its
//! mastering.

use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use egui::{
    Align2, Color32, ColorImage, FontId, Key, Modifiers, Pos2, Rect, Role, Sense, Stroke,
    TextureHandle, TextureOptions, Ui, WidgetInfo, pos2, vec2,
};
use egui_phosphor::regular as icon;
use fi_analysis::{Report, Spectrogram, spectrogram};
use fi_decode::OpenError;
use fi_model::FrameRange;
use fi_text::{Evidence, Texts, Value};

use super::app::{icon_button, name as control};
use super::graphs;
use super::theme;
use super::view::View;
use crate::session::TrackId;

/// Room for the figures at the left, below, and at the right.
const LEFT: f32 = 48.0;
const BELOW: f32 = 20.0;
const RIGHT: f32 = 58.0;
/// The strip above the picture where evidence is marked.
const ABOVE: f32 = 8.0;
/// A closer look is computed once the view has been still for this long.
const STILL: Duration = Duration::from_millis(150);
/// With this many columns on show, a closer look adds nothing.
const ENOUGH: usize = 512;
/// The step of a key or a button.
const STEP: f64 = 0.7;

/// What was computed, or why not.
type Answer = Result<Spectrogram, Failure>;

/// Why there is no spectrogram.
enum Failure {
    NotOpened(OpenError),
    /// An error of the application.
    Crashed,
}

/// An answer, with the number of its request.
type Numbered = (u64, Answer);

/// What the picture shows. The choice stays from one track to the next.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Kind {
    #[default]
    Spectrogram,
    Loudness,
    Spectrum,
}

/// The picture of one track, and what is being computed for it.
pub struct Picture {
    kind: Kind,
    track: Option<(TrackId, PathBuf)>,
    whole: Option<Answer>,
    detail: Option<Spectrogram>,
    view: Option<View>,
    channel: Option<usize>,
    marked: Option<Evidence>,
    /// Evidence asked for before the picture was there.
    pending: bool,
    /// When the view last changed.
    moved: Instant,
    request: Option<Request>,
    /// The last closer look asked for. It is not asked for twice, because
    /// the file may have changed and never give it.
    asked: Option<FrameRange>,
    /// Why the last closer look failed.
    failure: Option<Failure>,
    answers: (Sender<Numbered>, Receiver<Numbered>),
    next: u64,
    palette: Vec<Color32>,
    /// The picture as drawn, and what it was drawn from.
    texture: Option<(Drawn, TextureHandle)>,
}

struct Request {
    id: u64,
    cancel: Arc<AtomicBool>,
    is_detail: bool,
}

#[derive(PartialEq)]
struct Drawn {
    view: View,
    channel: Option<usize>,
    size: [usize; 2],
    source: Option<FrameRange>,
    levels: (f32, f32),
}

impl Default for Picture {
    fn default() -> Self {
        Self {
            kind: Kind::default(),
            track: None,
            whole: None,
            detail: None,
            view: None,
            channel: None,
            marked: None,
            pending: false,
            moved: Instant::now(),
            request: None,
            asked: None,
            failure: None,
            answers: channel(),
            next: 0,
            palette: palette(),
            texture: None,
        }
    }
}

impl Drop for Picture {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Picture {
    pub fn view(&self) -> Option<&View> {
        self.view.as_ref()
    }

    /// The range of the closer look, if there is one.
    pub fn detail(&self) -> Option<FrameRange> {
        self.detail.as_ref().map(|detail| detail.range)
    }

    /// Whether nothing is left to compute.
    pub fn is_ready(&self) -> bool {
        self.whole.is_some() && self.request.is_none() && !self.wants_detail()
    }

    /// Changes to a track, or to none. The one before is forgotten.
    pub fn choose(&mut self, ctx: &egui::Context, track: Option<(TrackId, &Path)>) {
        if self.track.as_ref().map(|(id, _)| *id) == track.map(|(id, _)| id) {
            return;
        }
        self.stop();
        self.track = track.map(|(id, path)| (id, path.to_owned()));
        (self.whole, self.detail, self.view) = (None, None, None);
        self.failure = None;
        (self.channel, self.marked, self.pending) = (None, None, false);
        self.texture = None;
        if self.track.is_some() {
            self.ask(ctx, None);
        }
    }

    /// Brings evidence into view and marks it.
    pub fn see(&mut self, evidence: Evidence) {
        self.kind = Kind::Spectrogram;
        self.marked = Some(evidence);
        self.pending = true;
    }

    fn stop(&mut self) {
        if let Some(request) = self.request.take() {
            request.cancel.store(true, Ordering::Relaxed);
            self.asked = None;
        }
    }

    /// Computes in another thread. A newer request ends the older.
    fn ask(&mut self, ctx: &egui::Context, range: Option<FrameRange>) {
        self.stop();
        let Some((_, path)) = &self.track else {
            return;
        };
        self.asked = range;
        self.failure = None;
        let cancel = Arc::new(AtomicBool::new(false));
        self.next += 1;
        self.request = Some(Request {
            id: self.next,
            cancel: Arc::clone(&cancel),
            is_detail: range.is_some(),
        });
        let (id, path, ctx) = (self.next, path.clone(), ctx.clone());
        let sender = self.answers.0.clone();
        std::thread::spawn(move || {
            let work = || spectrogram(&path, range, &cancel);
            let answer = match catch_unwind(AssertUnwindSafe(work)) {
                Ok(Ok(Some(done))) => Ok(done),
                // Cancelled: nobody waits for it.
                Ok(Ok(None)) => return,
                Ok(Err(error)) => Err(Failure::NotOpened(error)),
                Err(_) => Err(Failure::Crashed),
            };
            let _ = sender.send((id, answer));
            ctx.request_repaint();
        });
    }

    /// Takes in what was computed, and asks for what is missing.
    pub fn update(&mut self, ctx: &egui::Context) {
        while let Ok((id, answer)) = self.answers.1.try_recv() {
            let Some(request) = self.request.take_if(|request| request.id == id) else {
                continue;
            };
            if request.is_detail {
                match answer {
                    Ok(detail) => self.detail = Some(detail),
                    // The file went away: the whole is still worth showing.
                    Err(failure) => self.failure = Some(failure),
                }
            } else {
                if let Ok(whole) = &answer {
                    self.view = Some(View::new(whole.range, whole.sample_rate));
                }
                self.whole = Some(answer);
            }
        }
        if let (true, Some(view), Some(marked)) = (self.pending, &mut self.view, &self.marked) {
            view.see(&marked.ranges);
            self.pending = false;
            self.moved = Instant::now();
        }
        if self.wants_detail() && self.request.is_none() {
            let still = self.moved.elapsed();
            if still < STILL {
                ctx.request_repaint_after(STILL - still);
            } else if let Some(view) = &self.view {
                let range = view.range();
                self.ask(ctx, Some(range));
            }
        }
    }

    /// Whether what there is is too coarse for the view.
    fn wants_detail(&self) -> bool {
        let (Some(Ok(whole)), Some(view)) = (&self.whole, &self.view) else {
            return false;
        };
        let range = view.range();
        let fine = |of: &Spectrogram| {
            let column = of.column_range(0);
            let span = (column.end - column.start).max(1);
            let covers = of.range.start <= range.start && of.range.end >= range.end;
            covers && (span <= 32 || (range.end - range.start) / span >= ENOUGH as u64)
        };
        // A whole that never joined its columns can still be looked at closer.
        range != whole.range
            && self.asked != Some(range)
            && !fine(whole)
            && !self.detail.as_ref().is_some_and(fine)
    }

    /// The finest there is for the view.
    fn source(&self) -> Option<&Spectrogram> {
        let range = self.view?.range();
        let covers = |of: &&Spectrogram| of.range.start <= range.start && of.range.end >= range.end;
        let whole = self.whole.as_ref()?.as_ref().ok()?;
        Some(self.detail.as_ref().filter(covers).unwrap_or(whole))
    }

    pub fn show(&mut self, ui: &mut Ui, texts: &Texts, report: &Report, levels: (f32, f32)) {
        // The panel keeps its height while there is nothing to draw.
        ui.set_min_height(ui.available_height());
        let before = self.view;
        self.controls(ui, texts);
        match self.kind {
            Kind::Spectrogram => {}
            Kind::Loudness => return graphs::loudness(ui, texts, report),
            Kind::Spectrum => return graphs::spectrum(ui, texts, report),
        }
        match &self.whole {
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(texts.get("app-spectrogram-working", &[]));
                });
            }
            Some(Err(error)) => {
                ui.label(failed(texts, "app-spectrogram-failed", error));
            }
            Some(Ok(_)) => {
                if let Some(failure) = &self.failure {
                    ui.label(failed(texts, "app-spectrogram-closer-failed", failure));
                }
                self.picture(ui, texts, levels);
            }
        }
        if self.view != before {
            self.moved = Instant::now();
            // It was for a view that is gone.
            if self
                .request
                .as_ref()
                .is_some_and(|request| request.is_detail)
            {
                self.stop();
            }
            ui.ctx().request_repaint_after(STILL);
        }
    }

    fn controls(&mut self, ui: &mut Ui, texts: &Texts) {
        let channels = match &self.whole {
            Some(Ok(whole)) => whole.channels(),
            _ => 0,
        };
        ui.horizontal_wrapped(|ui| {
            for (kind, message) in [
                (Kind::Spectrogram, "app-spectrogram"),
                (Kind::Loudness, "app-loudness"),
                (Kind::Spectrum, "app-spectrum"),
            ] {
                let words = texts.get(message, &[]);
                let choice = ui.selectable_value(&mut self.kind, kind, words);
                if kind == Kind::Spectrogram {
                    choice.on_hover_text(texts.get("app-spectrogram-help", &[]));
                }
            }
            if self.kind != Kind::Spectrogram {
                return;
            }
            let Some(view) = &mut self.view else {
                return;
            };
            if channels > 1 {
                let name = |channel: Option<usize>| match channel {
                    None => texts.get("app-channel-mean", &[]),
                    Some(n) => texts.get("app-channel", &[("n", Value::Count(n as u64 + 1))]),
                };
                let choice = egui::ComboBox::from_id_salt("channel")
                    .selected_text(name(self.channel))
                    .show_ui(ui, |ui| {
                        for channel in std::iter::once(None).chain((0..channels).map(Some)) {
                            ui.selectable_value(&mut self.channel, channel, name(channel));
                        }
                    });
                control(&choice.response, &texts.get("app-channels", &[]));
            }
            let mut pressed = |icon, message| icon_button(ui, icon, &texts.get(message, &[]));
            if pressed(icon::MAGNIFYING_GLASS_PLUS, "app-zoom-in") {
                view.zoom_time(STEP, 0.5);
            }
            if pressed(icon::MAGNIFYING_GLASS_MINUS, "app-zoom-out") {
                view.zoom_time(1.0 / STEP, 0.5);
            }
            if pressed(icon::ARROWS_OUT_LINE_VERTICAL, "app-zoom-in-hz") {
                view.zoom_hz(STEP, 0.5);
            }
            if pressed(icon::ARROWS_IN_LINE_VERTICAL, "app-zoom-out-hz") {
                view.zoom_hz(1.0 / STEP, 0.5);
            }
            if pressed(icon::FRAME_CORNERS, "app-zoom-reset") {
                view.reset();
            }
            if self.request.is_some() {
                ui.spinner();
            }
        });
    }

    fn picture(&mut self, ui: &mut Ui, texts: &Texts, levels: (f32, f32)) {
        let size = ui.available_size().max(vec2(160.0, 80.0));
        let (outer, _) = ui.allocate_exact_size(size, Sense::hover());
        let rect = Rect::from_min_max(
            outer.min + vec2(LEFT, ABOVE),
            outer.max - vec2(RIGHT, BELOW),
        );
        let id = egui::Id::unique("spectrogram");
        let response = ui.interact(rect, id, Sense::click_and_drag());
        let help = texts.get("app-spectrogram", &[]);
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &help));
        if response.clicked() || response.dragged() {
            response.request_focus();
        }
        self.gestures(ui, &response, rect);
        self.draw(ui, rect, levels);
        if response.has_focus() {
            let stroke = Stroke::new(1.0, theme::ACCENT_300);
            let outside = egui::StrokeKind::Outside;
            ui.painter().rect_stroke(rect, 0.0, stroke, outside);
        }
        let (Some(view), Some(source)) = (self.view, self.source()) else {
            return;
        };
        axes(ui, rect, &view, source.sample_rate, texts);
        legend(ui, rect, &self.palette, levels);
        if let Some(marked) = &self.marked {
            mark(ui, rect, &view, marked);
        }
        if let Some(at) = response.hover_pos() {
            let share = share_of(rect, at);
            let (frame, hz) = (view.frame_at(share.0), view.hz_at(share.1));
            // What the point is drawn with: all the columns that share it.
            let point = 1.0 / f64::from(rect.width().max(1.0));
            let columns = columns_of(source, frame, view.frame_at(share.0 + point));
            let row = row_of(source, hz).round() as usize;
            if let Some(db) = highest(source, self.channel, &columns, &(row..row + 1)) {
                let text = texts.readout(frame as u64, source.sample_rate, hz as f32, db);
                readout(ui, rect, at, &text);
            }
        }
    }

    fn gestures(&mut self, ui: &Ui, response: &egui::Response, rect: Rect) {
        let Some(view) = &mut self.view else {
            return;
        };
        if let Some(at) = response.hover_pos() {
            let share = share_of(rect, at);
            let (wheel, zoom) = ui.input(|input| (input.smooth_scroll_delta(), input.zoom_delta()));
            if wheel.y != 0.0 {
                view.zoom_time((-f64::from(wheel.y) / 200.0).exp(), share.0);
            }
            if wheel.x != 0.0 {
                view.pan(-f64::from(wheel.x / rect.width()), 0.0);
            }
            if zoom != 1.0 {
                view.zoom_hz(1.0 / f64::from(zoom), share.1);
            }
        }
        if response.dragged() {
            let by = response.drag_delta();
            let (x, y) = (by.x / rect.width(), by.y / rect.height());
            view.pan(-f64::from(x), f64::from(y));
        }
        if !response.has_focus() {
            return;
        }
        // The arrows move the picture, not the focus.
        let filter = egui::EventFilter {
            vertical_arrows: true,
            horizontal_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        if pressed(Key::Plus) || pressed(Key::Equals) {
            view.zoom_time(STEP, 0.5);
        }
        if pressed(Key::Minus) {
            view.zoom_time(1.0 / STEP, 0.5);
        }
        if pressed(Key::PageUp) {
            view.zoom_hz(STEP, 0.5);
        }
        if pressed(Key::PageDown) {
            view.zoom_hz(1.0 / STEP, 0.5);
        }
        for (key, time, hz) in [
            (Key::ArrowLeft, -0.2, 0.0),
            (Key::ArrowRight, 0.2, 0.0),
            (Key::ArrowDown, 0.0, -0.2),
            (Key::ArrowUp, 0.0, 0.2),
        ] {
            if pressed(key) {
                view.pan(time, hz);
            }
        }
        if pressed(Key::Num0) {
            view.reset();
        }
    }

    /// Paints the levels, drawing them again only when something changed.
    fn draw(&mut self, ui: &Ui, rect: Rect, levels: (f32, f32)) {
        let (Some(view), Some(source)) = (self.view, self.source()) else {
            return;
        };
        let scale = ui.ctx().pixels_per_point();
        let dots = |points: f32| ((points * scale) as usize).clamp(1, 2048);
        let drawn = Drawn {
            view,
            channel: self.channel,
            size: [dots(rect.width()), dots(rect.height())],
            source: Some(source.range),
            levels,
        };
        if self.texture.as_ref().is_none_or(|(old, _)| *old != drawn) {
            let pixels = pixels(
                source,
                &drawn.view,
                drawn.channel,
                drawn.size,
                &self.palette,
                levels,
            );
            let image = ColorImage::new(drawn.size, pixels);
            let options = TextureOptions::NEAREST;
            match &mut self.texture {
                Some((old, texture)) => {
                    texture.set(image, options);
                    *old = drawn;
                }
                None => {
                    let texture = ui.ctx().load_texture("spectrogram", image, options);
                    self.texture = Some((drawn, texture));
                }
            }
        }
        if let Some((_, texture)) = &self.texture {
            let all = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
            ui.painter().image(texture.id(), rect, all, Color32::WHITE);
        }
    }
}

/// A position as shares of the picture, from the left and from the bottom.
fn share_of(rect: Rect, at: Pos2) -> (f64, f64) {
    let x = (at.x - rect.left()) / rect.width();
    let y = (rect.bottom() - at.y) / rect.height();
    (f64::from(x.clamp(0.0, 1.0)), f64::from(y.clamp(0.0, 1.0)))
}

/// The columns between two positions, at least one.
fn columns_of(source: &Spectrogram, from: f64, to: f64) -> Range<usize> {
    let first = column_of(source, from);
    first..column_of(source, to).max(first + 1)
}

fn failed(texts: &Texts, message: &str, failure: &Failure) -> String {
    let error = match failure {
        Failure::NotOpened(error) => texts.error(error),
        Failure::Crashed => texts.get("app-spectrogram-crashed", &[]),
    };
    texts.get(message, &[("error", Value::Text(error))])
}

fn column_of(source: &Spectrogram, frame: f64) -> usize {
    let first = source.column_range(0);
    let span = (first.end - first.start).max(1) as f64;
    let column = ((frame - source.range.start as f64) / span).max(0.0) as usize;
    column.min(source.columns().saturating_sub(1))
}

fn row_of(source: &Spectrogram, hz: f64) -> f64 {
    hz / f64::from(source.row_hz(1)).max(f64::MIN_POSITIVE)
}

/// The highest level of some columns and rows, so that neither a thin line nor
/// a click is lost where several share a pixel.
fn highest(
    source: &Spectrogram,
    channel: Option<usize>,
    columns: &Range<usize>,
    rows: &Range<usize>,
) -> Option<f32> {
    let levels = columns
        .clone()
        .flat_map(|column| rows.clone().map(move |row| (column, row)))
        .filter_map(|(column, row)| source.level(channel, column, row));
    levels.reduce(f32::max)
}

/// The colours of a picture of this size, by rows from the top.
pub fn pixels(
    source: &Spectrogram,
    view: &View,
    channel: Option<usize>,
    [width, height]: [usize; 2],
    palette: &[Color32],
    (low, high): (f32, f32),
) -> Vec<Color32> {
    let time = |x: usize| view.frame_at(x as f64 / width as f64);
    let columns: Vec<Range<usize>> = (0..width)
        .map(|x| columns_of(source, time(x), time(x + 1)))
        .collect();
    let color = |db: f32| {
        let share = (db - low) / (high - low).max(1.0);
        let step = (share.clamp(0.0, 1.0) * 255.0) as usize;
        palette.get(step).copied().unwrap_or(Color32::BLACK)
    };
    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        let edge = |y: usize| {
            let share = 1.0 - y as f64 / height as f64;
            row_of(source, view.hz_at(share))
        };
        let first = (edge(y + 1) + 0.5) as usize;
        let last = ((edge(y) + 0.5) as usize).max(first + 1);
        let rows = first..last;
        for columns in &columns {
            let db = highest(source, channel, columns, &rows);
            pixels.push(color(db.unwrap_or(Spectrogram::LOWEST)));
        }
    }
    pixels
}

/// 256 colours from dark violet to light yellow. Lightness grows evenly, so
/// that equal steps in level look equal.
pub fn palette() -> Vec<Color32> {
    (0..256)
        .map(|step| {
            let t = step as f32 / 255.0;
            let hue = (290.0 + 175.0 * t).to_radians();
            // Colourful in the middle, and nearly without colour at the ends.
            let chroma = 0.02 + 0.16 * (std::f32::consts::PI * t.powf(0.9)).sin();
            oklab(0.12 + 0.85 * t, chroma * hue.cos(), chroma * hue.sin())
        })
        .collect()
}

/// A colour of the Oklab space, in which lightness is as the eye sees it.
fn oklab(l: f32, a: f32, b: f32) -> Color32 {
    let long = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let medium = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let short = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let red = 4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short;
    let green = -1.268_438 * long + 2.609_757_4 * medium - 0.341_319_4 * short;
    let blue = -0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short;
    let byte = |linear: f32| {
        let linear = linear.clamp(0.0, 1.0);
        let value = if linear <= 0.003_130_8 {
            12.92 * linear
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };
        (value * 255.0).round() as u8
    };
    Color32::from_rgb(byte(red), byte(green), byte(blue))
}

/// A round step that leaves between `count` / 2 and `count` marks.
pub fn step(span: f64, count: f64, steps: &[f64]) -> f64 {
    let fits = |step: &&f64| span / **step <= count;
    steps
        .iter()
        .find(fits)
        .or(steps.last())
        .copied()
        .unwrap_or(span)
}

/// The marks of the frequencies, with room between them for `count` at most:
/// where each is, as a share of the height from the bottom, and its text.
pub fn hz_marks(view: &View, count: f64, texts: &Texts) -> Vec<(f64, String)> {
    let (low, high) = (view.hz_at(0.0), view.hz_at(1.0));
    let steps = [100.0, 200.0, 500.0, 1e3, 2e3, 5e3, 1e4, 2e4, 5e4, 1e5];
    let step = step(high - low, count, &steps);
    let mut marks = Vec::new();
    let mut hz = (low / step).ceil() * step;
    while hz <= high {
        let label = format!("{} kHz", texts.khz(hz as u32));
        marks.push((view.share_of_hz(hz), label));
        hz += step;
    }
    marks
}

/// The same for the times, from the left.
pub fn time_marks(view: &View, rate: u32, count: f64, texts: &Texts) -> Vec<(f64, String)> {
    let rate = f64::from(rate.max(1));
    let (low, high) = (view.frame_at(0.0) / rate, view.frame_at(1.0) / rate);
    let steps = [
        0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0,
        600.0, 1800.0, 3600.0, 7200.0,
    ];
    let step = step(high - low, count, &steps);
    let mut marks = Vec::new();
    let mut n = (low / step).ceil();
    while n * step <= high {
        let time = n * step;
        marks.push((view.share_of_frame(time * rate), texts.time(time, step)));
        n += 1.0;
    }
    marks
}

/// The levels written beside the colours: where, from the bottom.
pub fn level_marks((low, high): (f32, f32)) -> [(f32, String); 3] {
    let label = |db: f32| format!("{db:.0}").replace('-', "−");
    [
        (0.0, label(low)),
        (0.5, label((low + high) / 2.0)),
        (1.0, label(high)),
    ]
}

fn axes(ui: &Ui, rect: Rect, view: &View, rate: u32, texts: &Texts) {
    let painter = ui.painter();
    let font = FontId::proportional(11.0);
    let (ink, line) = (theme::NEUTRAL_400, Stroke::new(1.0, theme::NEUTRAL_700));
    for (share, label) in hz_marks(view, f64::from(rect.height()) / 28.0, texts) {
        let y = rect.bottom() - share as f32 * rect.height();
        let at = pos2(rect.left() - 6.0, y);
        painter.text(at, Align2::RIGHT_CENTER, label, font.clone(), ink);
        painter.line_segment([pos2(rect.left() - 4.0, y), pos2(rect.left(), y)], line);
    }
    for (share, label) in time_marks(view, rate, f64::from(rect.width()) / 80.0, texts) {
        let x = rect.left() + share as f32 * rect.width();
        let at = pos2(x, rect.bottom() + 5.0);
        painter.text(at, Align2::CENTER_TOP, label, font.clone(), ink);
        painter.line_segment([pos2(x, rect.bottom()), pos2(x, rect.bottom() + 4.0)], line);
    }
}

fn legend(ui: &Ui, rect: Rect, palette: &[Color32], levels: (f32, f32)) {
    let painter = ui.painter();
    let bar = Rect::from_min_max(
        rect.right_top() + vec2(8.0, 0.0),
        rect.right_bottom() + vec2(18.0, 0.0),
    );
    let height = bar.height() / palette.len().max(1) as f32;
    for (n, color) in palette.iter().enumerate() {
        let bottom = bar.bottom() - n as f32 * height;
        let top = bottom - height - 0.5;
        let piece = Rect::from_min_max(
            pos2(bar.left(), top.max(bar.top())),
            pos2(bar.right(), bottom),
        );
        painter.rect_filled(piece, 0.0, *color);
    }
    let font = FontId::proportional(11.0);
    for (share, label) in level_marks(levels) {
        let y = bar.bottom() - share * bar.height();
        let align = match share {
            0.0 => Align2::LEFT_BOTTOM,
            1.0 => Align2::LEFT_TOP,
            _ => Align2::LEFT_CENTER,
        };
        painter.text(
            pos2(bar.right() + 4.0, y),
            align,
            label,
            font.clone(),
            theme::NEUTRAL_400,
        );
    }
    // As far to the right as there is room: the last time ends below the bar.
    let at = pos2(rect.right() + RIGHT, bar.bottom() + 5.0);
    painter.text(at, Align2::RIGHT_TOP, "dBFS", font, theme::NEUTRAL_400);
}

/// Marks where evidence is: its times above the picture, and its frequency
/// across it.
fn mark(ui: &Ui, rect: Rect, view: &View, marked: &Evidence) {
    let painter = ui.painter();
    for range in &marked.ranges {
        let x = |frame: u64| {
            let share = view.share_of_frame(frame as f64).clamp(0.0, 1.0);
            rect.left() + share as f32 * rect.width()
        };
        let (left, right) = (x(range.start), x(range.end));
        if right > left {
            let strip = Rect::from_min_max(
                pos2(left, rect.top() - ABOVE + 1.0),
                pos2(right.max(left + 2.0), rect.top() - 2.0),
            );
            painter.rect_filled(strip, 0.0, theme::DOUBT);
        }
    }
    if let Some(hz) = marked.hz {
        let share = view.share_of_hz(f64::from(hz));
        if (0.0..=1.0).contains(&share) {
            let y = rect.bottom() - share as f32 * rect.height();
            let line = [pos2(rect.left(), y), pos2(rect.right(), y)];
            // On a dark edge, so that it is seen on every colour.
            painter.line_segment(line, Stroke::new(3.0, Color32::from_black_alpha(140)));
            let dashes = egui::Shape::dashed_line(&line, Stroke::new(1.5, theme::DOUBT), 8.0, 5.0);
            painter.extend(dashes);
        }
    }
}

pub fn readout(ui: &mut Ui, rect: Rect, at: Pos2, text: &str) {
    let font = FontId::proportional(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, theme::TEXT);
    let size = galley.size() + vec2(12.0, 6.0);
    let mut corner = at + vec2(14.0, -size.y - 8.0);
    corner.x = corner.x.min(rect.right() - size.x).max(rect.left());
    corner.y = corner.y.max(rect.top());
    let place = Rect::from_min_size(corner, size);
    ui.painter()
        .rect_filled(place, 0.0, theme::BG.gamma_multiply(0.9));
    ui.painter()
        .galley(corner + vec2(6.0, 3.0), galley, theme::TEXT);
    let response = ui.interact(place, egui::Id::unique("readout"), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minute of silence with a click every second, in one channel.
    fn clicks() -> Spectrogram {
        let mut data = vec![0u8; 60 * 44_100 * 2];
        for second in 0..60 {
            let at = (second * 44_100 + 22_050) * 2;
            data[at..at + 2].copy_from_slice(&30_000i16.to_le_bytes());
        }
        let mut out = b"RIFF".to_vec();
        out.extend((36 + data.len() as u32).to_le_bytes());
        out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        out.extend(44_100u32.to_le_bytes());
        out.extend(88_200u32.to_le_bytes());
        out.extend(b"\x02\0\x10\0data");
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(data);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("clicks.wav");
        std::fs::write(&path, out).unwrap();
        let done = spectrogram(&path, None, &AtomicBool::new(false));
        done.unwrap().unwrap()
    }

    #[test]
    fn a_narrow_picture_loses_no_click() {
        let source = clicks();
        let view = View::new(source.range, source.sample_rate);
        let palette = palette();
        let row = pixels(&source, &view, None, [240, 10], &palette, (-120.0, 0.0));
        let row = &row[..240];
        let lit = |second: usize| {
            let at = second * 4 + 2;
            row[at - 1..=at + 1]
                .iter()
                .any(|color| *color != palette[0])
        };
        let lost: Vec<usize> = (0..60).filter(|second| !lit(*second)).collect();
        assert!(lost.is_empty(), "{lost:?}");
    }
}
