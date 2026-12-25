//! Results as files to keep or to send. The picture is drawn apart from the
//! window, so that the same track gives the same picture.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use ab_glyph::{Font, FontRef, Glyph, GlyphId, PxScale, ScaleFont, point};
use egui::Color32;
use fi_album::Album;
use fi_analysis::{Report, Spectrogram, spectrogram};
use fi_text::{Texts, Value, printable};

use crate::store;
use crate::ui::View;
use crate::ui::look::look_of;
use crate::ui::spectrogram::{hz_marks, level_marks, palette, pixels, time_marks};
use crate::ui::theme;

/// The size of every picture.
pub const SIZE: [usize; 2] = [1600, 900];

/// The room at each side.
const MARGIN: f32 = 40.0;
const ROOM: f32 = SIZE[0] as f32 - 2.0 * MARGIN;
/// The left, top, right and bottom of the spectrogram.
const PLOT: [usize; 4] = [130, 300, 1480, 800];
/// The strip of colours beside it.
const BAR: [usize; 2] = [1496, 1516];
/// The text of the scales.
const SMALL: f32 = 20.0;

/// What is written on a picture, and where. Apart from the painting, which
/// takes much longer.
pub struct Layout<'a> {
    fonts: Option<[FontRef<'a>; 3]>,
    pub lines: Vec<Line>,
    /// The short lines of the scales: left, top, width and height.
    ticks: Vec<[usize; 4]>,
}

/// A text in its place.
pub struct Line {
    pub text: String,
    /// The left, top, right and bottom.
    pub place: [f32; 4],
    face: Face,
    size: f32,
    color: Color32,
}

/// A picture.
pub struct Picture {
    /// Red, green and blue, by rows from the top.
    pub rgb: Vec<u8>,
    /// The left, top, right and bottom of the spectrogram.
    pub plot: [usize; 4],
}

#[derive(Clone, Copy)]
enum Face {
    Regular,
    Bold,
    Icons,
}

/// How a text is written.
struct Pen<'a> {
    font: &'a FontRef<'a>,
    size: f32,
}

impl Pen<'_> {
    /// The glyphs of a line that starts at 0, and its width.
    fn line(&self, text: &str) -> (Vec<Glyph>, f32) {
        let font = self.font.as_scaled(PxScale::from(self.size));
        let (mut glyphs, mut x) = (Vec::new(), 0.0);
        let mut last: Option<GlyphId> = None;
        for c in text.chars() {
            let id = font.glyph_id(c);
            x += last.map_or(0.0, |last| font.kern(last, id));
            glyphs.push(id.with_scale_and_position(self.size, point(x, font.ascent())));
            x += font.h_advance(id);
            last = Some(id);
        }
        (glyphs, x)
    }

    fn width(&self, text: &str) -> f32 {
        self.line(text).1
    }

    fn height(&self) -> f32 {
        self.font.as_scaled(PxScale::from(self.size)).height()
    }

    /// As much of a text as there is room for, with a mark if some is gone.
    fn cut(&self, text: &str, room: f32) -> String {
        if self.width(text) <= room {
            return text.to_owned();
        }
        let mut kept: Vec<char> = Vec::new();
        for c in text.chars() {
            kept.push(c);
            let with_mark = kept.iter().chain(&['…']).collect::<String>();
            if self.width(&with_mark) > room {
                kept.pop();
                break;
            }
        }
        kept.iter().collect::<String>().trim_end().to_owned() + "…"
    }

    /// A text in lines of whole words. The last of `most` is cut.
    fn wrap(&self, text: &str, room: f32, most: usize) -> Vec<String> {
        let mut lines: Vec<String> = vec![String::new()];
        for word in text.split_whitespace() {
            let full = lines.len() == most;
            let Some(line) = lines.last_mut() else { break };
            let longer = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if full || line.is_empty() || self.width(&longer) <= room {
                *line = longer;
            } else {
                lines.push(word.to_owned());
            }
        }
        lines.iter().map(|line| self.cut(line, room)).collect()
    }
}

/// Which point of a text is at the place given.
#[derive(Clone, Copy)]
enum Anchor {
    LeftTop,
    CenterTop,
    RightMiddle,
    LeftMiddle,
}

impl Layout<'_> {
    /// The result of a track above its spectrogram. `name` is that of its
    /// file; `levels` are those that the colours go over.
    pub fn new(
        texts: &Texts,
        name: &str,
        report: &Report,
        source: &Spectrogram,
        levels: (f32, f32),
    ) -> Self {
        let fonts = [
            theme::INTER_400,
            theme::INTER_600,
            egui_phosphor::Variant::Fill.font_bytes(),
        ];
        let mut layout = Self {
            // They come with the program, and its tests read them.
            fonts: match fonts.map(FontRef::try_from_slice) {
                [Ok(regular), Ok(bold), Ok(icons)] => Some([regular, bold, icons]),
                _ => None,
            },
            lines: Vec::new(),
            ticks: Vec::new(),
        };
        layout.result(texts, name, report);
        layout.scales(texts, source, levels);
        layout
    }

    fn result(&mut self, texts: &Texts, name: &str, report: &Report) {
        use Face::{Bold, Icons, Regular};
        let (text, quiet) = (theme::TEXT, theme::NEUTRAL_400);
        let format = printable(&texts.format(&report.info));
        let look = look_of(texts, report);
        let left = Anchor::LeftTop;
        self.write(Bold, 38.0, text, &printable(name), [MARGIN, 28.0], left);
        self.write(Regular, 23.0, quiet, &format, [MARGIN, 74.0], left);
        self.write(Icons, 44.0, look.color, look.icon, [MARGIN, 118.0], left);
        let at = [MARGIN + 58.0, 116.0];
        self.write(Bold, 38.0, look.color, &look.words, at, left);
        let integrity = Value::Text(texts.integrity(report));
        let integrity = texts.get("app-integrity", &[("result", integrity)]);
        self.write(Regular, 23.0, quiet, &integrity, [MARGIN, 172.0], left);
        // The usual figures come first.
        if let Some(figures) = texts.explain(report).mastering.first() {
            let lines = self
                .pen(Regular, 23.0)
                .map(|pen| (pen.wrap(&figures.text, ROOM, 2), pen.height()));
            let (lines, height) = lines.unwrap_or_default();
            for (n, line) in lines.iter().enumerate() {
                let at = [MARGIN, 206.0 + n as f32 * height];
                self.write(Regular, 23.0, text, line, at, left);
            }
        }
        let signature = texts.signature();
        self.write(Regular, 23.0, quiet, &signature, [MARGIN, 852.0], left);
    }

    fn scales(&mut self, texts: &Texts, source: &Spectrogram, levels: (f32, f32)) {
        let [left, top, right, bottom] = PLOT;
        let (width, height) = ((right - left) as f32, (bottom - top) as f32);
        let view = View::new(source.range, source.sample_rate);
        let mut label = |text: &str, at, anchor| {
            self.write(Face::Regular, SMALL, theme::NEUTRAL_400, text, at, anchor);
        };
        let above = [BAR[0] as f32, top as f32 - 38.0];
        label("dBFS", above, Anchor::LeftTop);
        for (share, text) in level_marks(levels) {
            let at = [BAR[1] as f32 + 8.0, bottom as f32 - share * height];
            label(&text, at, Anchor::LeftMiddle);
        }
        let mut ticks = Vec::new();
        for (share, text) in hz_marks(&view, 12.0, texts) {
            let y = bottom as f32 - share as f32 * height;
            ticks.push([left - 8, y as usize, 8, 1]);
            label(&text, [left as f32 - 14.0, y], Anchor::RightMiddle);
        }
        for (share, text) in time_marks(&view, source.sample_rate, 12.0, texts) {
            let x = left as f32 + share as f32 * width;
            ticks.push([x as usize, bottom, 1, 8]);
            label(&text, [x, bottom as f32 + 14.0], Anchor::CenterTop);
        }
        self.ticks = ticks;
    }

    fn pen(&self, face: Face, size: f32) -> Option<Pen<'_>> {
        let [regular, bold, icons] = self.fonts.as_ref()?;
        let font = match face {
            Face::Regular => regular,
            Face::Bold => bold,
            Face::Icons => icons,
        };
        Some(Pen { font, size })
    }

    /// Puts a text, cut if it is wider than the picture.
    fn write(
        &mut self,
        face: Face,
        size: f32,
        color: Color32,
        text: &str,
        [x, y]: [f32; 2],
        anchor: Anchor,
    ) {
        let Some(pen) = self.pen(face, size) else {
            return;
        };
        let text = pen.cut(text, ROOM);
        let (width, height) = (pen.line(&text).1, pen.height());
        let (left, top) = match anchor {
            Anchor::LeftTop => (x, y),
            Anchor::CenterTop => (x - width / 2.0, y),
            Anchor::RightMiddle => (x - width, y - height / 2.0),
            Anchor::LeftMiddle => (x, y - height / 2.0),
        };
        self.lines.push(Line {
            text,
            place: [left, top, left + width, top + height],
            face,
            size,
            color,
        });
    }

    /// Paints it all. `source` and `levels` are those it was made for.
    pub fn paint(&self, source: &Spectrogram, levels: (f32, f32)) -> Picture {
        let mut picture = Picture {
            rgb: channels(theme::BG).repeat(SIZE[0] * SIZE[1]),
            plot: PLOT,
        };
        let [left, top, right, bottom] = PLOT;
        let (width, height) = (right - left, bottom - top);
        let view = View::new(source.range, source.sample_rate);
        let palette = palette();
        let colors = pixels(source, &view, None, [width, height], &palette, levels);
        for (y, row) in colors.chunks(width).enumerate() {
            for (x, color) in row.iter().enumerate() {
                picture.dot(left + x, top + y, *color, 1.0);
            }
        }
        for y in 0..height {
            let step = (height - 1 - y) * palette.len() / height;
            let color = palette.get(step).copied().unwrap_or_default();
            for x in BAR[0]..BAR[1] {
                picture.dot(x, top + y, color, 1.0);
            }
        }
        for [left, top, width, height] in &self.ticks {
            for (x, y) in (0..*width).flat_map(|x| (0..*height).map(move |y| (x, y))) {
                picture.dot(left + x, top + y, theme::NEUTRAL_700, 1.0);
            }
        }
        for line in &self.lines {
            if let Some(pen) = self.pen(line.face, line.size) {
                picture.ink(&pen, line);
            }
        }
        picture
    }
}

impl Picture {
    fn ink(&mut self, pen: &Pen, line: &Line) {
        let [left, top, ..] = line.place;
        for mut glyph in pen.line(&line.text).0 {
            glyph.position.x += left;
            glyph.position.y += top;
            let Some(shape) = pen.font.outline_glyph(glyph) else {
                continue;
            };
            let corner = shape.px_bounds().min;
            shape.draw(|x, y, cover| {
                let (x, y) = (corner.x + x as f32, corner.y + y as f32);
                if x >= 0.0 && y >= 0.0 {
                    self.dot(x as usize, y as usize, line.color, cover.min(1.0));
                }
            });
        }
    }

    /// Paints a point over what is there. Outside, nothing.
    fn dot(&mut self, x: usize, y: usize, color: Color32, cover: f32) {
        if x >= SIZE[0] {
            return;
        }
        let at = (y * SIZE[0] + x) * 3;
        let Some(under) = self.rgb.get_mut(at..at + 3) else {
            return;
        };
        for (old, new) in under.iter_mut().zip(channels(color)) {
            let mixed = f32::from(*old) * (1.0 - cover) + f32::from(new) * cover;
            *old = mixed.round() as u8;
        }
    }

    pub fn png(&self) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, SIZE[0] as u32, SIZE[1] as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.rgb)?;
        writer.finish()?;
        Ok(out)
    }
}

fn channels(color: Color32) -> [u8; 3] {
    [color.r(), color.g(), color.b()]
}

/// What can be saved, as it was when the person asked for it.
pub enum Export {
    Track {
        path: PathBuf,
        report: Arc<Report>,
    },
    Album(Arc<Album>),
    /// The levels are those that the colours go over.
    Picture {
        path: PathBuf,
        report: Arc<Report>,
        levels: (f32, f32),
    },
}

impl Export {
    /// The ending of its files.
    pub fn ending(&self) -> &'static str {
        match self {
            Self::Track { .. } | Self::Album(_) => "txt",
            Self::Picture { .. } => "png",
        }
    }

    /// The name to offer for its file.
    pub fn name(&self) -> String {
        let name = match self {
            Self::Track { path, .. } | Self::Picture { path, .. } => path.file_stem(),
            Self::Album(album) => album.folder.file_name(),
        };
        let name = name.unwrap_or_default().to_string_lossy();
        file_name(&name, self.ending())
    }

    /// Writes it in the language of `texts`, and gives the place where it is.
    /// The error is for the person.
    pub fn save(&self, texts: &Texts, chosen: &Path) -> Result<PathBuf, String> {
        let bytes = match self {
            Self::Track { path, report } => {
                texts.track_report(&whole_name(path), report).into_bytes()
            }
            Self::Album(album) => texts
                .album_report(&whole_name(&album.folder), album)
                .into_bytes(),
            Self::Picture {
                path,
                report,
                levels,
            } => {
                let crashed = || texts.get("error-crashed", &[]);
                let source = spectrogram(path, None, &AtomicBool::new(false))
                    .map_err(|error| texts.error(&error))?
                    .ok_or_else(crashed)?;
                Layout::new(texts, &whole_name(path), report, &source, *levels)
                    .paint(&source, *levels)
                    .png()
                    .map_err(|error| error.to_string())?
            }
        };
        let place = place(chosen, self.ending());
        store::replace(&place, &bytes).map_err(|error| error.to_string())?;
        Ok(place)
    }
}

fn whole_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// The longest name offered, in bytes: every system takes 255.
const LONGEST: usize = 200;

/// A name that every system takes for a file.
pub fn file_name(name: &str, ending: &str) -> String {
    let refused = |c: char| c.is_control() || "<>:\"/\\|?*".contains(c);
    let mut clean = String::new();
    for c in name.chars().map(|c| if refused(c) { '_' } else { c }) {
        if clean.len() + c.len_utf8() + ending.len() + 2 > LONGEST {
            break;
        }
        clean.push(c);
    }
    let clean = clean.trim_end_matches([' ', '.']);
    // Windows keeps these for devices, whatever comes after the point.
    let first = clean.split('.').next().unwrap_or_default();
    let first = first.trim_end().to_ascii_lowercase();
    let is_port = |name: &str| {
        let number = name.strip_prefix("com").or(name.strip_prefix("lpt"));
        number.is_some_and(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_digit()))
    };
    let is_device = ["", "con", "prn", "aux", "nul"].contains(&first.as_str()) || is_port(&first);
    let mark = if is_device { "_" } else { "" };
    format!("{mark}{clean}.{ending}")
}

/// The place to write at. It always has the ending, so that no choice is a
/// file of audio; with one that the person did not write, it is none of the
/// files that are there.
pub fn place(chosen: &Path, ending: &str) -> PathBuf {
    let has = chosen.extension();
    if has.is_some_and(|has| has.eq_ignore_ascii_case(ending)) {
        return chosen.to_owned();
    }
    let name = whole_name(chosen);
    let numbered = (2..).map(|n| format!("{name} ({n}).{ending}"));
    let mut names = std::iter::once(format!("{name}.{ending}")).chain(numbered);
    let free = names.find_map(|name| {
        let place = chosen.with_file_name(name);
        // A link that leads nowhere is there too.
        place.symlink_metadata().is_err().then_some(place)
    });
    free.unwrap_or_else(|| chosen.with_file_name(format!("{name}.{ending}")))
}
