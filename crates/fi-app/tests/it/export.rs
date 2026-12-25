use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use fi_analysis::{Report, Spectrogram, analyze, spectrogram};
use fi_app::cache::Stamp;
use fi_app::export::{Export, Found, Layout, Picture, SIZE, file_name, place};
use fi_app::ui::theme;
use fi_model::{Headline, Integrity};
use fi_text::{LOCALES, Texts};

/// A tone in every channel, 16 bits.
fn tone(rate: u32, channels: u16, hz: f64, seconds: f64) -> Vec<u8> {
    let mut data = Vec::new();
    for n in 0..(f64::from(rate) * seconds) as u64 {
        let turn = std::f64::consts::TAU * hz * n as f64 / f64::from(rate);
        let sample = (turn.sin() * 16_000.0) as i16;
        for _ in 0..channels {
            data.extend(sample.to_le_bytes());
        }
    }
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0");
    out.extend(channels.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * u32::from(channels) * 2).to_le_bytes());
    out.extend((channels * 2).to_le_bytes());
    out.extend(b"\x10\0data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

fn examined(bytes: Vec<u8>) -> (Report, Spectrogram) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.wav");
    std::fs::write(&path, bytes).unwrap();
    let go = AtomicBool::new(false);
    let report = analyze(&path, &go).unwrap().unwrap();
    let picture = spectrogram(&path, None, &go).unwrap().unwrap();
    (report, picture)
}

fn found(path: &Path, report: &Arc<Report>) -> Found {
    Found {
        path: path.to_owned(),
        report: Arc::clone(report),
        is_kept: false,
        stamp: Stamp::of(path),
    }
}

const LEVELS: (f32, f32) = (-120.0, 0.0);

fn draw(language: &str, (report, source): &(Report, Spectrogram)) -> Picture {
    let layout = Layout::new(
        &Texts::new(language),
        "a.wav",
        report,
        false,
        source,
        LEVELS,
    );
    layout.paint(source, LEVELS)
}

#[test]
fn a_tone_is_drawn_at_its_frequency() {
    let track = examined(tone(44_100, 2, 11_025.0, 0.5));
    let picture = draw("en-US", &track);
    let [left, top, right, bottom] = picture.plot;
    let light = |y: usize| {
        let at = (y * SIZE[0] + (left + right) / 2) * 3;
        picture.rgb[at..at + 3]
            .iter()
            .map(|c| u32::from(*c))
            .sum::<u32>()
    };
    let brightest = (top..bottom).max_by_key(|y| light(*y)).unwrap();
    // Half of 22 050 Hz: the middle.
    assert!(brightest.abs_diff((top + bottom) / 2) <= 3, "{brightest}");
    let layout = Layout::new(&Texts::new("en-US"), "", &track.0, false, &track.1, LEVELS);
    let marks: Vec<_> = layout.lines.iter().map(|line| &line.text).collect();
    assert!(marks.iter().any(|text| *text == "10 kHz"), "{marks:?}");
    assert!(marks.iter().any(|text| *text == "dBFS"), "{marks:?}");
}

#[test]
fn every_text_is_inside_and_none_over_another() {
    let long = "A very long name of a track, with its artist and its album ".repeat(6) + ".flac";
    let mut kinds = vec![
        examined(tone(44_100, 2, 1_000.0, 4.0)),
        // Neither loud nor long enough for any figure.
        examined(tone(8_000, 1, 1_000.0, 0.01)),
        examined(tone(192_000, 6, 1_000.0, 0.2)),
    ];
    for headline in [
        Headline::Damaged,
        Headline::AlmostCertain,
        Headline::Suspicious,
        Headline::NotAssessed,
    ] {
        let (mut report, source) = examined(tone(44_100, 1, 1_000.0, 0.1));
        report.headline = headline;
        report.integrity = Integrity::Damaged;
        kinds.push((report, source));
    }
    for locale in LOCALES {
        let texts = Texts::new(locale.tag);
        for (report, source) in &kinds {
            for name in ["a.wav", "", "日本\n語 👂.flac", &long, &"W".repeat(400)] {
                let layout = Layout::new(&texts, name, report, false, source, LEVELS);
                let lines = layout.lines.iter();
                let said: Vec<_> = lines.map(|line| (line.place, &line.text)).collect();
                let says = |text: &str| said.iter().any(|(_, t)| *t == text);
                assert!(says(&texts.headline(report)), "{said:?}");
                let whole = texts.integrity(report);
                assert!(said.iter().any(|(_, t)| t.contains(&whole)), "{said:?}");
                assert!(says(&texts.signature()), "{said:?}");
                assert!(says(&texts.format(&report.info)), "{said:?}");
                for (n, (at, text)) in said.iter().enumerate() {
                    let [left, top, right, bottom] = *at;
                    let inside = left >= 0.0
                        && top >= 0.0
                        && right <= SIZE[0] as f32
                        && bottom <= SIZE[1] as f32;
                    assert!(inside, "{}: {text} at {at:?}", locale.tag);
                    for (other, words) in &said[n + 1..] {
                        let apart = right <= other[0]
                            || other[2] <= left
                            || bottom <= other[1]
                            || other[3] <= top;
                        assert!(apart, "{}: {text} over {words}", locale.tag);
                    }
                }
            }
        }
    }
}

#[test]
fn the_same_track_gives_the_same_picture() {
    let track = examined(tone(44_100, 2, 1_000.0, 0.5));
    let first = draw("es-ES", &track).png().unwrap();
    assert!(!first.is_empty());
    assert_eq!(first, draw("es-ES", &track).png().unwrap());
}

#[test]
fn the_file_is_a_png_of_that_size() {
    let picture = draw("en-US", &examined(tone(44_100, 2, 1_000.0, 0.5)));
    let file = picture.png().unwrap();
    let mut reader = png::Decoder::new(io::Cursor::new(file))
        .read_info()
        .unwrap();
    let mut rgb = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgb).unwrap();
    assert_eq!([info.width as usize, info.height as usize], SIZE);
    assert_eq!(rgb, picture.rgb);
}

#[test]
fn no_place_is_one_of_audio() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    assert_eq!(place(&at("a.txt"), "txt"), at("a.txt"));
    assert_eq!(place(&at("a.TXT"), "txt"), at("a.TXT"));
    assert_eq!(place(&at("a"), "txt"), at("a.txt"));
    assert_eq!(place(&at("Vol. 2"), "png"), at("Vol. 2.png"));
    assert_eq!(place(&at("a.flac"), "txt"), at("a.flac.txt"));
    // The person agreed to replace what they chose, and nothing else.
    std::fs::write(at("a.txt"), "mine").unwrap();
    std::fs::write(at("a (2).txt"), "mine").unwrap();
    assert_eq!(place(&at("a"), "txt"), at("a (3).txt"));
    assert_eq!(place(&at("a.txt"), "txt"), at("a.txt"));
}

#[test]
fn a_name_is_offered_that_every_system_takes() {
    assert_eq!(file_name("01 - Añb", "txt"), "01 - Añb.txt");
    assert_eq!(
        file_name("a/b\\c:d*e?f\"g<h>i|j\n", "txt"),
        "a_b_c_d_e_f_g_h_i_j_.txt"
    );
    assert_eq!(file_name("", "txt"), "_.txt");
    assert_eq!(file_name("..", "png"), "_.png");
    assert_eq!(file_name("con", "txt"), "_con.txt");
    assert_eq!(file_name("COM1.live", "txt"), "_COM1.live.txt");
    assert_eq!(file_name("Vol. 2. ", "txt"), "Vol. 2.txt");
    let long = file_name(&"日".repeat(300), "txt");
    assert!(long.len() <= 200 && long.ends_with("日.txt"), "{long}");
}

#[test]
fn what_is_saved_is_the_report_or_the_picture() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.b.wav");
    std::fs::write(&path, tone(44_100, 2, 1_000.0, 0.5)).unwrap();
    let report = Arc::new(analyze(&path, &AtomicBool::new(false)).unwrap().unwrap());
    let texts = Texts::new("es-ES");
    let found = found(&path, &report);
    let track = Export::Track(found.clone(), None);
    assert_eq!(track.name(), "a.b.txt");
    let saved = track.save(&texts, &dir.path().join("out")).unwrap();
    assert_eq!(saved, dir.path().join("out.txt"));
    let written = std::fs::read_to_string(&saved).unwrap();
    assert_eq!(written, texts.track_report("a.b.wav", &report, false, None));

    let picture = Export::Picture(found, LEVELS);
    assert_eq!(picture.name(), "a.b.png");
    let saved = picture.save(&texts, &dir.path().join("out")).unwrap();
    assert!(std::fs::read(saved).unwrap().starts_with(b"\x89PNG"));

    // Without the audio there is a report still, but no picture.
    std::fs::remove_file(&path).unwrap();
    assert!(track.save(&texts, &dir.path().join("again")).is_ok());
    let why = picture.save(&texts, &dir.path().join("again")).unwrap_err();
    assert!(!why.is_empty());
    assert!(!dir.path().join("again.png").exists());
    let nowhere = Path::new("/nowhere/at/all.txt");
    assert!(track.save(&texts, nowhere).is_err());
    // Nothing unfinished stays.
    let left = std::fs::read_dir(dir.path()).unwrap().count();
    assert_eq!(left, 3);
}

#[cfg(unix)]
#[test]
fn a_link_is_replaced_and_not_what_it_leads_to() {
    let dir = tempfile::tempdir().unwrap();
    let audio = dir.path().join("a.wav");
    let bytes = tone(44_100, 1, 1_000.0, 0.2);
    std::fs::write(&audio, &bytes).unwrap();
    let link = dir.path().join("a.txt");
    std::os::unix::fs::symlink(&audio, &link).unwrap();
    let report = Arc::new(analyze(&audio, &AtomicBool::new(false)).unwrap().unwrap());
    let export = Export::Track(found(&audio, &report), None);
    export.save(&Texts::new("en-US"), &link).unwrap();
    assert_eq!(std::fs::read(&audio).unwrap(), bytes);
    assert!(std::fs::read(&link).unwrap().starts_with(b"a.wav"));
}

#[test]
fn the_font_has_every_letter() {
    use ab_glyph::Font;
    for bytes in [theme::INTER_400, theme::INTER_600] {
        let font = ab_glyph::FontRef::try_from_slice(bytes).unwrap();
        for locale in LOCALES {
            let texts = locale.source.lines().chain([locale.name]);
            for c in texts.flat_map(str::chars) {
                let is_there = font.glyph_id(c) != ab_glyph::GlyphId(0);
                assert!(is_there, "{}: {c:?}", locale.tag);
            }
        }
    }
}

#[test]
fn a_picture_of_a_kept_result_says_so() {
    let (report, source) = examined(tone(44_100, 2, 1_000.0, 0.1));
    let texts = Texts::new("en-US");
    let says = |is_kept| {
        let layout = Layout::new(&texts, "a.wav", &report, is_kept, &source, LEVELS);
        let mut lines = layout.lines.iter();
        lines.any(|line| line.text.contains("the last time it was read"))
    };
    assert!(says(true) && !says(false));
}

#[test]
fn a_picture_is_not_made_of_two_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.wav");
    std::fs::write(&path, tone(44_100, 2, 1_000.0, 0.1)).unwrap();
    let report = Arc::new(analyze(&path, &AtomicBool::new(false)).unwrap().unwrap());
    let found = found(&path, &report);
    std::fs::write(&path, tone(44_100, 2, 1_000.0, 1.0)).unwrap();
    let texts = Texts::new("en-US");
    let out = dir.path().join("out.png");
    let why = Export::Picture(found, LEVELS)
        .save(&texts, &out)
        .unwrap_err();
    assert!(why.contains("has changed"), "{why}");
    assert!(!out.exists());
}

#[test]
fn a_name_is_drawn_in_the_letters_that_the_window_has() {
    let (report, source) = examined(tone(44_100, 1, 1_000.0, 0.1));
    let texts = Texts::new("en-US");
    // Two letters that are missing give the same box.
    for (one, other) in [("Чжш", "Дбю"), ("Ωδη", "Σλπ")] {
        let draw = |name| {
            let layout = Layout::new(&texts, name, &report, false, &source, LEVELS);
            let picture = layout.paint(&source, LEVELS);
            let top = picture.rgb.chunks(SIZE[0] * 3).take(70);
            top.map(|row| row.iter().map(|c| u64::from(*c)).sum::<u64>())
                .collect::<Vec<_>>()
        };
        assert!(draw(one) != draw(other), "{one} {other}");
    }
}
