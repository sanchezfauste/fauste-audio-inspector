//! Takes the pictures of the guide in the real window:
//! `screenshots <language> <folder with the album> <folder to write>`.
//!
//! It finds what to press by the names that a screen reader is told, so the
//! same scene works in every language. No sound device is used: what would be
//! heard goes nowhere. `scripts/site/screenshots.sh` runs it.

use std::collections::VecDeque;
use std::error::Error;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use eframe::App;
use egui::{Event, PointerButton, Pos2, Rect, ViewportCommand, pos2, vec2};
use fi_app::settings::Settings;
use fi_app::ui::{Files, InspectorApp, texts_of, theme};
use fi_listen::{Control, ListenError, Pair, Playing, Sink};
use fi_text::{Texts, Value};

/// Of the window, in points.
const SIZE: [f32; 2] = [1280.0, 800.0];
/// Dots for each point, for the pictures to be sharp.
const SCALE: f32 = 1.5;
/// The list of tracks, at the left.
const LIST: f32 = 300.0;
/// For the window to be still after something was pressed.
const STILL: Duration = Duration::from_millis(500);
const PATIENCE: Duration = Duration::from_secs(180);

/// What is in the picture.
#[derive(Clone, Copy)]
enum Part {
    Window,
    List,
    /// The explanation of the chosen track.
    Result,
    /// The spectrogram and the graphs.
    Graphs,
    /// The dialog with this title.
    Dialog(&'static str),
}

enum Step {
    /// Presses what has this name, or a name that starts with it.
    Press(String),
    /// Waits for something with this name.
    Wait(String),
    /// Waits for the track on show to have its spectrogram.
    Drawn,
    /// Rolls the wheel over the explanation.
    Roll(f32),
    Shoot(&'static str, Part),
}

/// What the window tells to a screen reader, and what is pressed in it.
#[derive(Default)]
struct Hand {
    names: Vec<(String, Rect)>,
    events: Vec<Event>,
}

struct Reader(Arc<Mutex<Hand>>);

impl egui::Plugin for Reader {
    fn debug_name(&self) -> &'static str {
        "screenshots"
    }

    fn input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        let mut hand = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // The pointer of the system has no say.
        input
            .events
            .retain(|event| !matches!(event, Event::PointerMoved(_)));
        input.events.append(&mut hand.events);
    }

    fn output_hook(&mut self, _: &egui::Context, output: &mut egui::FullOutput) {
        let Some(update) = &output.platform_output.accesskit_update else {
            return;
        };
        let names = update.nodes.iter().filter_map(|(_, node)| {
            let name = node.label().or_else(|| node.value())?;
            let at = node.bounds()?;
            let (from, to) = ((at.x0, at.y0), (at.x1, at.y1));
            let point = |(x, y): (f64, f64)| pos2(x as f32, y as f32);
            Some((name.to_owned(), Rect::from_min_max(point(from), point(to))))
        });
        let mut hand = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        hand.names = names.collect();
    }
}

/// A device that nobody hears.
struct Nowhere;

impl Sink for Nowhere {
    fn rate(&self, wanted: u32) -> Result<u32, ListenError> {
        Ok(wanted)
    }

    fn start(&self, _: Pair, volume: f32) -> Result<Playing, ListenError> {
        Ok(Playing::new(Arc::new(Control::new(volume))).0)
    }
}

struct Scene {
    app: InspectorApp,
    texts: Texts,
    hand: Arc<Mutex<Hand>>,
    steps: VecDeque<Step>,
    out: PathBuf,
    /// When the last step was done, and since when the next one waits.
    since: Instant,
    shot: Option<(PathBuf, Rect, mpsc::Receiver<Arc<egui::ColorImage>>)>,
}

impl Scene {
    fn find(&self, name: &str) -> Option<Rect> {
        let hand = self.hand.lock().unwrap_or_else(PoisonError::into_inner);
        let names = || hand.names.iter();
        let whole = names().find(|(known, _)| known == name);
        let found = whole.or_else(|| names().find(|(known, _)| known.starts_with(name)));
        found.map(|(_, at)| *at)
    }

    fn send(&self, events: impl IntoIterator<Item = Event>) {
        let mut hand = self.hand.lock().unwrap_or_else(PoisonError::into_inner);
        hand.events.extend(events);
    }

    fn press(&self, at: Pos2) {
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.send([Event::PointerMoved(at), button(true), button(false)]);
    }

    fn part(&self, ctx: &egui::Context, part: Part) -> Rect {
        let window = ctx.content_rect();
        let graphs = self.find(&self.texts.get("app-spectrogram", &[]));
        let split = graphs.map_or(window.bottom(), |tab| tab.top() - 12.0);
        match part {
            Part::Window => window,
            Part::List => window.with_max_x(LIST).with_max_y(360.0),
            Part::Result => window.with_min_x(LIST).with_max_y(split).with_min_y(44.0),
            Part::Graphs => window.with_min_x(LIST).with_min_y(split),
            Part::Dialog(title) => {
                let id = egui::Id::unique(title);
                let dialog = ctx.memory(|memory| memory.area_rect(id));
                dialog.unwrap_or(window).intersect(window)
            }
        }
    }

    /// Does the next step, if its time has come.
    fn act(&mut self, ctx: &egui::Context) -> Result<(), Box<dyn Error>> {
        if let Some((file, part, picture)) = &self.shot {
            let Ok(picture) = picture.try_recv() else {
                return Ok(());
            };
            write(&picture, *part, file)?;
            self.shot = None;
            self.since = Instant::now();
        }
        if self.since.elapsed() < STILL {
            return Ok(());
        }
        let Some(step) = self.steps.front() else {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return Ok(());
        };
        let is_done = match step {
            Step::Press(name) => match self.find(name) {
                Some(at) => {
                    self.press(at.center());
                    self.send([Event::PointerGone]);
                    true
                }
                None => false,
            },
            Step::Wait(name) => self.find(name).is_some(),
            Step::Drawn => {
                let progress = self.app.session().progress();
                let is_analysed = progress.all > 0 && progress.done == progress.all;
                is_analysed && !progress.listing && self.app.picture().is_ready()
            }
            Step::Roll(points) => {
                let at = Event::PointerMoved(pos2(LIST + 200.0, 260.0));
                let wheel = Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    source: egui::MouseWheelSource::Wheel,
                    delta: vec2(0.0, -points),
                    phase: egui::TouchPhase::Move,
                    modifiers: egui::Modifiers::NONE,
                };
                self.send([at, wheel]);
                true
            }
            Step::Shoot(name, part) => {
                let (sender, picture) = mpsc::channel();
                let taken = egui::ScreenshotCallback::new(move |image| {
                    let _ = sender.send(image);
                });
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(taken));
                let file = self.out.join(name).with_extension("png");
                self.shot = Some((file, self.part(ctx, *part), picture));
                true
            }
        };
        if is_done {
            self.steps.pop_front();
            self.since = Instant::now();
        } else if self.since.elapsed() > PATIENCE {
            let name = match step {
                Step::Press(name) | Step::Wait(name) => name,
                _ => "the spectrogram",
            };
            return Err(format!("it never came: {name}").into());
        }
        Ok(())
    }
}

/// Writes a part of the window.
fn write(
    picture: &egui::ColorImage,
    part: Rect,
    file: &std::path::Path,
) -> Result<(), Box<dyn Error>> {
    let [width, height] = picture.resolution();
    let dots = |points: f32, most: usize| ((points * SCALE).round().max(0.0) as usize).min(most);
    let (left, right) = (dots(part.left(), width), dots(part.right(), width));
    let (top, bottom) = (dots(part.top(), height), dots(part.bottom(), height));
    let mut bytes = Vec::new();
    for row in picture.pixels().chunks(width).take(bottom).skip(top) {
        let row = row.iter().take(right).skip(left);
        bytes.extend(row.flat_map(|dot| [dot.r(), dot.g(), dot.b()]));
    }
    let out = std::io::BufWriter::new(std::fs::File::create(file)?);
    let mut png = png::Encoder::new(out, (right - left) as u32, (bottom - top) as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header()?.write_image_data(&bytes)?;
    println!("{}", file.display());
    Ok(())
}

impl App for Scene {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.logic(ctx, frame);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
        if let Err(error) = self.act(ui.ctx()) {
            eprintln!("screenshots: {error}");
            std::process::exit(1);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(20));
    }
}

/// The window from the start, and what the guide speaks of.
fn scene(texts: &Texts) -> VecDeque<Step> {
    let say = |message| texts.get(message, &[]);
    let press = |message| Step::Press(say(message));
    let track = |name: &str| Step::Press(name.to_owned());
    let round = texts.get(
        "app-listen-round",
        &[("n", Value::Count(1)), ("rounds", Value::Count(16))],
    );
    VecDeque::from([
        Step::Drawn,
        track("02 - Paper Boats.flac"),
        Step::Drawn,
        Step::Shoot("main-screen", Part::Window),
        Step::Shoot("guide/list", Part::List),
        Step::Shoot("guide/result", Part::Result),
        // What was found, marked on the spectrogram.
        Step::Press(format!("{}: ", say("app-show"))),
        Step::Drawn,
        Step::Shoot("guide/spectrogram", Part::Graphs),
        press("app-loudness"),
        Step::Shoot("guide/loudness", Part::Graphs),
        press("app-spectrum"),
        Step::Shoot("guide/average-spectrum", Part::Graphs),
        press("app-spectrogram"),
        press("app-save"),
        Step::Shoot("guide/save", Part::Result),
        track("04 - Slow Tide.flac"),
        // The first press only closes the menu.
        track("04 - Slow Tide.flac"),
        Step::Drawn,
        Step::Shoot("guide/damaged", Part::Result),
        Step::Roll(2000.0),
        Step::Shoot("guide/album", Part::Result),
        track("03 - North Window.flac"),
        Step::Drawn,
        Step::Shoot("guide/no-indications", Part::Result),
        press("app-settings"),
        Step::Shoot("guide/settings", Part::Dialog("app-settings")),
        press("app-close"),
        press("app-listen"),
        Step::Shoot("guide/compare", Part::Dialog("app-listen")),
        press("app-listen-prepare"),
        Step::Wait(say("app-listen-start-test")),
        Step::Shoot("guide/compare-listen", Part::Dialog("app-listen")),
        press("app-listen-start-test"),
        Step::Wait(round),
        Step::Shoot("guide/blind-test", Part::Dialog("app-listen")),
    ])
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [language, album, out] = args.as_slice() else {
        return Err("screenshots <language> <folder with the album> <folder to write>".into());
    };
    let (album, out) = (PathBuf::from(album), PathBuf::from(out));
    std::fs::create_dir_all(out.join("guide"))?;
    let settings = Settings {
        language: Some(language.clone()),
        ..Settings::default()
    };
    // Results are kept, for the settings to be as a person sees them.
    let kept = tempfile::tempdir()?;
    let files = Files {
        cache: Some(kept.path().join("cache")),
        ..Files::default()
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([SIZE[0] * SCALE, SIZE[1] * SCALE])
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        "fauste-audio-inspector-screenshots",
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            theme::apply(ctx);
            ctx.set_pixels_per_point(SCALE);
            ctx.all_styles_mut(|style| style.animation_time = 0.0);
            ctx.enable_accesskit();
            let hand = Arc::<Mutex<Hand>>::default();
            ctx.add_plugin(Reader(hand.clone()));
            let texts = texts_of(&settings);
            let mut app = InspectorApp::new(ctx, settings, files)?;
            app.set_sink(Arc::new(Nowhere));
            app.session_mut().add(vec![album]);
            Ok(Box::new(Scene {
                steps: scene(&texts),
                app,
                texts,
                hand,
                out,
                since: Instant::now(),
                shot: None,
            }))
        }),
    )?;
    drop(kept);
    Ok(())
}
