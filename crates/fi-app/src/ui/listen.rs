//! Comparing by ear: what to compare, hearing it, and the blind test.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use egui::{Align, Context, FontFamily, Key, Layout, Modifiers, RichText, Ui};
use egui_phosphor::regular as icon;
use fi_listen::{
    BITRATES, ListenError, Plan, Ready, SECONDS, Score, Side, Sink, Trial, With, can_simulate,
    prepare,
};
use fi_text::{Texts, Value, clock};

use super::app::name as control;
use super::dialogs::dialog;
use super::list::file_name;
use super::theme;
use crate::session::{Session, Track, TrackId, TrackState};

/// Of all the bitrates, the first to try: whoever hears nothing there can stop
/// looking.
const FIRST_BITRATE: u32 = 128;
/// How much longer or shorter another edition may be, in seconds.
const ALIKE: f64 = 30.0;
/// The most tracks to choose from.
const MOST: usize = 100;
/// A passage may be louder than what was playing before.
const VOLUME: f32 = 0.5;

/// Another track of the list that may be the same recording.
struct Other {
    path: PathBuf,
    name: String,
}

enum Step {
    Choosing,
    Preparing(Preparing),
    Hearing(Ready),
    Testing(Ready, Trial),
    Told(Ready, Score),
}

/// Two sounds that are being prepared, in another thread.
struct Preparing {
    answer: Receiver<Result<Option<Ready>, ListenError>>,
    cancel: Arc<AtomicBool>,
}

impl Drop for Preparing {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

pub struct Listening {
    track: PathBuf,
    seconds: f64,
    start: f64,
    with: With,
    others: Vec<Other>,
    volume: f32,
    step: Step,
    /// Why the last try did not work.
    problem: Option<String>,
}

/// How long a track is.
fn seconds(track: &Track) -> Option<f64> {
    let TrackState::Done(report) = &track.state else {
        return None;
    };
    let frames = report.outcome.decoded_frames as f64;
    Some(frames / f64::from(report.info.sample_rate.max(1)))
}

impl Listening {
    pub fn new(session: &Session, id: TrackId) -> Option<Self> {
        let track = session.track(id)?;
        let long = seconds(track)?;
        let TrackState::Done(report) = &track.state else {
            return None;
        };
        let mut others: Vec<(f64, &Path)> = session
            .tracks()
            .iter()
            .filter(|other| other.id != id)
            .filter_map(|other| Some(((seconds(other)? - long).abs(), other.path.as_path())))
            .filter(|(apart, _)| *apart <= ALIKE)
            .collect();
        others.sort_by(|a, b| a.0.total_cmp(&b.0));
        others.truncate(MOST);
        let others: Vec<Other> = others
            .iter()
            .map(|(_, path)| Other {
                name: name_among(path, &track.path, &others),
                path: path.to_path_buf(),
            })
            .collect();
        let with = match others.first() {
            Some(other) if !can_simulate(report.info.sample_rate) => With::File(other.path.clone()),
            _ => With::Mp3(FIRST_BITRATE),
        };
        Some(Self {
            track: track.path.clone(),
            seconds: long,
            start: ((long - SECONDS) / 2.0).max(0.0).floor(),
            with,
            others,
            volume: VOLUME,
            step: Step::Choosing,
            problem: None,
        })
    }

    fn ready(&self) -> Option<&Ready> {
        match &self.step {
            Step::Hearing(ready) | Step::Testing(ready, _) | Step::Told(ready, _) => Some(ready),
            Step::Choosing | Step::Preparing(_) => None,
        }
    }

    fn prepare(&mut self, ctx: &Context, sink: &Arc<dyn Sink>) {
        self.problem = None;
        let plan = Plan {
            track: self.track.clone(),
            start: self.start,
            seconds: (self.seconds - self.start).min(SECONDS),
            with: self.with.clone(),
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let (sender, answer) = channel();
        let (sink, ctx, volume) = (sink.clone(), ctx.clone(), self.volume);
        let stop = cancel.clone();
        std::thread::spawn(move || {
            let work = AssertUnwindSafe(|| prepare(&plan, &*sink, volume, &stop));
            // After a crash nothing is sent, and the window sees that.
            if let Ok(ready) = catch_unwind(work) {
                let _ = sender.send(ready);
            }
            drop(sender);
            ctx.request_repaint();
        });
        self.step = Step::Preparing(Preparing { answer, cancel });
    }

    /// Takes what was prepared, and sees whether the device goes on.
    fn update(&mut self, ctx: &Context, texts: &Texts) {
        if let Step::Preparing(preparing) = &self.step {
            match preparing.answer.try_recv() {
                Ok(Ok(Some(ready))) => {
                    ready.playing.control.set_volume(self.volume);
                    self.step = Step::Hearing(ready);
                }
                Ok(Err(error)) => self.fail(reason(texts, &error)),
                Ok(Ok(None)) => self.step = Step::Choosing,
                Err(TryRecvError::Disconnected) => {
                    self.fail(texts.get("listen-error-crashed", &[]))
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        let control = self.ready().map(|ready| ready.playing.control.clone());
        if let Some(control) = control {
            if control.is_lost() {
                self.fail(texts.get("app-listen-lost", &[]));
            } else {
                // Nobody else says that the device has gone.
                let soon = if control.is_playing() { 50 } else { 500 };
                ctx.request_repaint_after(Duration::from_millis(soon));
            }
        }
    }

    fn fail(&mut self, reason: String) {
        self.problem = Some(reason);
        self.step = Step::Choosing;
    }

    /// Shows it over the window; false when it was closed.
    pub fn show(&mut self, ctx: &Context, texts: &Texts, sink: &Arc<dyn Sink>) -> bool {
        self.update(ctx, texts);
        self.keys(ctx);
        // A click beside the dialog must not end a test.
        let is_test = matches!(self.step, Step::Testing(..));
        dialog(ctx, texts, "app-listen", !is_test, |ui| {
            if let Some(problem) = &self.problem {
                let words = format!("{}  {problem}", icon::WARNING);
                ui.label(RichText::new(words).color(theme::ACCENT_300));
            }
            match self.step {
                Step::Choosing => self.choose(ui, texts, sink),
                Step::Preparing(_) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(texts.get("app-listen-preparing", &[]));
                    });
                }
                Step::Hearing(_) => self.hear(ui, texts),
                Step::Testing(..) => self.test(ui, texts),
                Step::Told(_, score) => self.tell(ui, texts, score),
            }
        })
    }

    fn keys(&self, ctx: &Context) {
        let Some(ready) = self.ready() else {
            return;
        };
        let control = &ready.playing.control;
        let pressed = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, side) in [(Key::A, Side::A), (Key::B, Side::B)] {
            if pressed(key) {
                control.play(side);
            }
        }
        if let Step::Testing(_, trial) = &self.step
            && pressed(Key::X)
        {
            control.play(trial.x());
        }
        // When nothing sounds, it presses the button that has the focus.
        if control.is_playing() && pressed(Key::Space) {
            control.stop();
        }
    }

    /// What to compare.
    fn choose(&mut self, ui: &mut Ui, texts: &Texts, sink: &Arc<dyn Sink>) {
        ui.label(texts.get("app-listen-help", &[]));
        ui.add_space(4.0);
        let grid = egui::Grid::new("listen").num_columns(2);
        grid.spacing([24.0, 12.0]).show(ui, |ui| {
            let from = texts.get("app-listen-start", &[]);
            ui.label(&from);
            let last = (self.seconds - SECONDS).max(0.0).floor();
            let slider = egui::Slider::new(&mut self.start, 0.0..=last)
                .step_by(1.0)
                .custom_formatter(|at, _| clock(at as u64, 1))
                .custom_parser(position);
            control(&ui.add_enabled(last > 0.0, slider), &from);
            ui.end_row();

            let label = texts.get("app-listen-with", &[]);
            ui.label(&label);
            let mp3 = |kbps: u32| texts.get("app-listen-mp3", &[("kbps", number(kbps))]);
            let chosen = match &self.with {
                With::Mp3(kbps) => mp3(*kbps),
                With::File(path) => self.name_of(path),
            };
            let choice = egui::ComboBox::from_id_salt("with")
                .width(280.0)
                .truncate()
                .selected_text(chosen)
                .show_ui(ui, |ui| {
                    for kbps in BITRATES {
                        ui.selectable_value(&mut self.with, With::Mp3(kbps), mp3(kbps));
                    }
                    for other in &self.others {
                        let with = With::File(other.path.clone());
                        ui.selectable_value(&mut self.with, with, &other.name);
                    }
                });
            control(&choice.response, &label);
            ui.end_row();
        });
        ui.add_space(4.0);
        if ui.button(texts.get("app-listen-prepare", &[])).clicked() {
            self.prepare(ui.ctx(), sink);
        }
    }

    fn name_of(&self, path: &Path) -> String {
        let other = self.others.iter().find(|other| other.path == path);
        other.map_or_else(|| file_name(path), |other| other.name.clone())
    }

    /// What B is, for a sentence.
    fn other(&self, texts: &Texts) -> String {
        match &self.with {
            With::Mp3(kbps) => texts.get("app-listen-mp3-name", &[("kbps", number(*kbps))]),
            With::File(path) => self.name_of(path),
        }
    }

    /// The buttons to hear them, and the volume. `x` only in a test.
    fn player(&mut self, ui: &mut Ui, texts: &Texts, x: Option<Side>) {
        let Some(sound) = self.ready().map(|ready| ready.playing.control.clone()) else {
            return;
        };
        ui.horizontal(|ui| {
            let sounds = [("A", Some(Side::A)), ("B", Some(Side::B)), ("X", x)];
            for (name, side) in sounds {
                let Some(side) = side else { continue };
                let words = RichText::new(name).size(20.0);
                let words = words.family(FontFamily::Name(theme::SEMIBOLD.into()));
                let button = egui::Button::new(words).min_size([56.0, 40.0].into());
                if ui.add(button).clicked() {
                    sound.play(side);
                }
            }
            let stop = egui::Button::new(texts.get("app-listen-stop", &[]));
            let stop = stop.min_size([56.0, 40.0].into());
            if ui.add_enabled(sound.is_playing(), stop).clicked() {
                sound.stop();
            }
        });
        let share = if sound.is_playing() {
            sound.share()
        } else {
            0.0
        };
        ui.add(egui::ProgressBar::new(share).desired_height(4.0));
        ui.horizontal(|ui| {
            let words = texts.get("app-listen-volume", &[]);
            ui.label(&words);
            let slider = egui::Slider::new(&mut self.volume, 0.0..=1.0).show_value(false);
            let slider = ui.add(slider);
            control(&slider, &words);
            if slider.changed() {
                sound.set_volume(self.volume);
            }
        });
        ui.add_space(4.0);
    }

    /// Free listening.
    fn hear(&mut self, ui: &mut Ui, texts: &Texts) {
        let other = Value::Text(self.other(texts));
        ui.label(texts.get("app-listen-free", &[("other", other)]));
        self.player(ui, texts, None);
        if let Some(rate) = self.ready().and_then(|ready| ready.converted) {
            let khz = Value::Text(texts.khz(rate));
            ui.label(texts.get("app-listen-converted", &[("khz", khz)]));
        }
        if matches!(self.with, With::File(_)) {
            ui.label(texts.get("app-listen-levelled", &[]));
        }
        ui.horizontal(|ui| {
            if ui.button(texts.get("app-listen-start-test", &[])).clicked() {
                self.start_test(texts);
            }
            if ui.button(texts.get("app-listen-change", &[])).clicked() {
                self.step = Step::Choosing;
            }
        });
    }

    fn start_test(&mut self, texts: &Texts) {
        let Some(trial) = Trial::new() else {
            // No system lacks it; without lots there is no test.
            self.problem = Some(texts.get("listen-error-crashed", &[]));
            return;
        };
        self.advance(|ready| Step::Testing(ready, trial));
    }

    /// Goes on with the same two sounds, in silence.
    fn advance(&mut self, next: impl FnOnce(Ready) -> Step) {
        self.step = match std::mem::replace(&mut self.step, Step::Choosing) {
            Step::Hearing(ready) | Step::Testing(ready, _) | Step::Told(ready, _) => {
                ready.playing.control.stop();
                next(ready)
            }
            other => other,
        };
    }

    fn test(&mut self, ui: &mut Ui, texts: &Texts) {
        let Step::Testing(_, trial) = &self.step else {
            return;
        };
        let (x, (round, rounds)) = (trial.x(), trial.round());
        let counts = [
            ("n", Value::Count(round as u64)),
            ("rounds", Value::Count(rounds as u64)),
        ];
        let title = RichText::new(texts.get("app-listen-round", &counts)).size(16.0);
        ui.label(title.family(FontFamily::Name(theme::SEMIBOLD.into())));
        ui.label(texts.get("app-listen-test-help", &[]));
        self.player(ui, texts, Some(x));
        let mut said = None;
        let mut leave = false;
        ui.horizontal(|ui| {
            for (words, side) in [
                ("app-listen-x-is-a", Side::A),
                ("app-listen-x-is-b", Side::B),
            ] {
                if ui.button(texts.get(words, &[])).clicked() {
                    said = Some(side);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                leave = ui.button(texts.get("app-listen-leave", &[])).clicked();
            });
        });
        if leave {
            self.advance(Step::Hearing);
        } else if let Some(side) = said
            && let Step::Testing(ready, trial) = &mut self.step
        {
            // The next X starts from silence: going on would let one hear the
            // change between two of them, which nobody asked for.
            ready.playing.control.stop();
            trial.answer(side);
            if let Some(score) = trial.score() {
                self.advance(|ready| Step::Told(ready, score));
            }
        }
    }

    fn tell(&mut self, ui: &mut Ui, texts: &Texts, score: Score) {
        let counts = [
            ("right", Value::Count(score.right as u64)),
            ("rounds", Value::Count(score.rounds as u64)),
        ];
        let title = RichText::new(texts.get("app-listen-score", &counts)).size(18.0);
        ui.label(title.family(FontFamily::Name(theme::SEMIBOLD.into())));
        let chance = score.chance();
        let percent = Value::Text(percent(texts, chance));
        ui.label(texts.get("app-listen-chance", &[("percent", percent)]));
        ui.label(texts.get(meaning(chance), &[]));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button(texts.get("app-listen-again", &[])).clicked() {
                self.start_test(texts);
            }
            if ui.button(texts.get("app-listen-change", &[])).clicked() {
                self.step = Step::Choosing;
            }
        });
    }
}

fn number(kbps: u32) -> Value {
    Value::Text(kbps.to_string())
}

/// The name of a file, and its folder's if another one is called the same.
fn name_among(path: &Path, track: &Path, all: &[(f64, &Path)]) -> String {
    let name = file_name(path);
    let alike = all
        .iter()
        .filter(|(_, other)| other.file_name() == path.file_name());
    let is_alone = alike.count() < 2 && track.file_name() != path.file_name();
    match path.parent() {
        Some(folder) if !is_alone => format!("{name} ({})", file_name(folder)),
        _ => name,
    }
}

/// What the chance of guessing as well says of a person.
fn meaning(chance: f64) -> &'static str {
    if chance < 0.01 {
        "app-listen-told"
    } else if chance < 0.05 {
        "app-listen-maybe"
    } else {
        "app-listen-not"
    }
}

/// With one decimal, and never a zero: chance always has some.
fn percent(texts: &Texts, chance: f64) -> String {
    let percent = (chance * 100.0) as f32;
    if percent < 0.05 {
        format!("< {}", texts.decimal(0.1, 1))
    } else {
        texts.decimal(percent, 1)
    }
}

/// Seconds, or minutes and seconds, as someone writes them.
fn position(text: &str) -> Option<f64> {
    text.trim().split(':').try_fold(0.0, |sum, part| {
        let part: f64 = part.trim().parse().ok()?;
        (part >= 0.0).then_some(sum * 60.0 + part)
    })
}

/// Why two sounds cannot be compared, for the person.
fn reason(texts: &Texts, error: &ListenError) -> String {
    let with = |message, error: &String| {
        let error = Value::Text(error.clone());
        texts.get(message, &[("error", error)])
    };
    match error {
        ListenError::Open(error) => texts.error(error),
        ListenError::Channels => texts.get("listen-error-channels", &[]),
        ListenError::Short => texts.get("listen-error-short", &[]),
        ListenError::Silence => texts.get("listen-error-silence", &[]),
        ListenError::Rate => texts.get("listen-error-rate", &[]),
        ListenError::Strange => texts.get("listen-error-strange", &[]),
        ListenError::Different => texts.get("listen-error-different", &[]),
        ListenError::Encoder(error) => with("listen-error-encoder", error),
        ListenError::NoDevice => texts.get("listen-error-no-device", &[]),
        ListenError::Device(error) => with("listen-error-device", error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_is_read_as_it_is_written() {
        assert_eq!(position("83"), Some(83.0));
        assert_eq!(position(" 1:23 "), Some(83.0));
        assert_eq!(position("1:00:01"), Some(3601.0));
        assert_eq!(position("1:-3"), None);
        assert_eq!(position("later"), None);
    }

    #[test]
    fn a_result_means_what_chance_allows() {
        let texts = Texts::new("es-ES");
        let of = |right| {
            let chance = Score { right, rounds: 16 }.chance();
            (meaning(chance), percent(&texts, chance))
        };
        assert_eq!(of(16), ("app-listen-told", "< 0,1".to_owned()));
        assert_eq!(of(14), ("app-listen-told", "0,2".to_owned()));
        assert_eq!(of(13), ("app-listen-maybe", "1,1".to_owned()));
        assert_eq!(of(12), ("app-listen-maybe", "3,8".to_owned()));
        assert_eq!(of(11), ("app-listen-not", "10,5".to_owned()));
        assert_eq!(of(0), ("app-listen-not", "100,0".to_owned()));
    }

    #[test]
    fn two_files_of_one_name_are_told_apart() {
        let (a, b) = (Path::new("/m/first/1.flac"), Path::new("/m/other/1.flac"));
        let c = Path::new("/m/other/2.flac");
        let all = [(0.0, b), (0.0, c)];
        assert_eq!(name_among(b, a, &all), "1.flac (other)");
        assert_eq!(name_among(c, a, &all), "2.flac");
    }
}
