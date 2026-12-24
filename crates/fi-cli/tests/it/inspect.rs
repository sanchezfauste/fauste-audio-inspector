use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::{TempDir, tempdir};

fn inspect(args: &[&str], paths: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fauste-inspect"))
        .args(if args.contains(&"--lang") {
            &[][..]
        } else {
            &["--lang", "en-US"]
        })
        .args(args)
        .args(paths)
        .output()
        .unwrap()
}

fn text(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

/// One second of noise: too short to be assessed, but healthy.
fn wav() -> Vec<u8> {
    let mut state = 1u32;
    let mut data: Vec<u8> = (0..44_100 * 4)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect();
    // It ends in silence, so that it is not cut.
    let end = data.len() - 4000;
    data[end..].fill(0);
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    out.extend(44_100u32.to_le_bytes());
    out.extend(176_400u32.to_le_bytes());
    out.extend(b"\x04\0\x10\0data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

fn folder(files: &[(&str, &[u8])]) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    for (name, bytes) in files {
        std::fs::write(dir.path().join(name), bytes).unwrap();
    }
    let path = dir.path().to_owned();
    (dir, path)
}

#[test]
fn a_healthy_folder_ends_with_0_and_keeps_its_order() {
    let wav = wav();
    let names = ["1.wav", "2.wav", "10.wav", "11.wav"];
    let files: Vec<(&str, &[u8])> = names.iter().map(|n| (*n, &wav[..])).collect();
    let (_dir, path) = folder(&files);
    let output = inspect(&["--jobs", "4"], &[&path]);
    let text = text(&output);
    let shown: Vec<&str> = text
        .lines()
        .filter(|l| !l.starts_with(' '))
        .map(|l| l.split(' ').next().unwrap())
        .collect();
    assert_eq!(shown, names, "{text}");
    assert!(text.contains("Not assessed"), "{text}");
    assert_eq!(output.status.code(), Some(0), "{text}");
}

#[test]
fn a_damaged_file_ends_with_1() {
    let wav = wav();
    let (_dir, path) = folder(&[("a.wav", &wav[..wav.len() / 2])]);
    let output = inspect(&[], &[&path]);
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output).contains("Damaged"));
    assert!(text(&output).contains("ends early"));
}

#[test]
fn an_unreadable_file_ends_with_2_and_the_rest_is_shown() {
    let wav = wav();
    let (_dir, path) = folder(&[
        ("1.flac", b"nothing"),
        ("2.wav", &wav[..wav.len() / 2]),
        ("3.dsf", b"DSD "),
    ]);
    let output = inspect(&[], &[&path]);
    let text = text(&output);
    assert_eq!(output.status.code(), Some(2), "{text}");
    assert_eq!(text.matches("Not analysed").count(), 2, "{text}");
    assert!(text.contains("2.wav"), "{text}");
}

#[test]
fn a_missing_path_ends_with_2() {
    let output = inspect(&[], &[Path::new("/nowhere/a.flac")]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output).contains("Not analysed"));
}

#[test]
fn a_folder_without_audio_says_so() {
    let (_dir, path) = folder(&[("cover.jpg", b"x")]);
    let output = inspect(&[], &[&path]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no audio files"));
}

#[test]
fn wrong_arguments_end_with_2() {
    for args in [
        &["--nonsense"][..],
        &["--jobs", "many"],
        &["--jobs", "0"],
        &[],
    ] {
        assert_eq!(inspect(args, &[]).status.code(), Some(2), "{args:?}");
    }
}

#[cfg(unix)]
#[test]
fn escape_sequences_in_names_are_not_printed() {
    let wav = wav();
    let (_dir, path) = folder(&[("a\u{1b}[31m\n\u{202e}b.wav", &wav[..])]);
    let text = text(&inspect(&[], &[&path]));
    assert!(!text.contains(['\u{1b}', '\u{202e}']), "{text:?}");
    assert!(
        text.starts_with("a\u{fffd}[31m\u{fffd}\u{fffd}b.wav"),
        "{text:?}"
    );
}

#[test]
fn a_closed_pipe_is_quiet() {
    let wav = wav();
    let (_dir, path) = folder(&[("1.wav", &wav[..]), ("2.wav", &wav[..])]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_fauste-inspect"))
        .arg(&path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
fn why_prints_every_heading_that_has_something_to_say() {
    let wav = wav();
    let (_dir, path) = folder(&[("a.wav", &wav[..wav.len() / 2])]);
    let text = text(&inspect(&["--why"], &[&path]));
    for heading in ["Why?", "What else could explain it?", "What can I do?"] {
        assert!(text.contains(heading), "{heading}: {text}");
    }
}

#[test]
fn spanish_is_spanish() {
    let wav = wav();
    let (_dir, path) = folder(&[("a.wav", &wav[..])]);
    let run = |args: &[&str]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_fauste-inspect"));
        text(&command.args(args).output().unwrap())
    };
    assert!(run(&["--lang", "es", path.to_str().unwrap()]).contains("No evaluado"));
    assert!(run(&["--lang=es-ES", "--help"]).contains("Examina archivos"));
    assert!(run(&["--help", "--lang", "en"]).contains("Examines audio"));
}

#[test]
fn files_of_several_folders_can_be_told_apart() {
    let wav = wav();
    let (_dir, path) = folder(&[]);
    let discs = ["CD 1", "CD 2"].map(|disc| path.join(disc));
    for disc in &discs {
        std::fs::create_dir(disc).unwrap();
        std::fs::write(disc.join("01.wav"), &wav).unwrap();
    }
    let text = text(&inspect(&[], &[&discs[0], &discs[1]]));
    for disc in &discs {
        let name = disc.join("01.wav");
        assert!(text.contains(name.to_str().unwrap()), "{text}");
    }
}

/// Noise that no other seed gives.
fn track(seed: u32) -> Vec<u8> {
    let mut wav = wav();
    let mut state = seed;
    let end = wav.len() - 4000;
    for byte in &mut wav[44..end] {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        *byte = (state >> 24) as u8;
    }
    wav
}

/// The log of a rip of these tracks.
fn log(tracks: &[&[u8]]) -> String {
    let mut log = "Exact Audio Copy V1.6\r\n".to_owned();
    for (n, wav) in tracks.iter().enumerate() {
        let mut crc = fi_dsp::Crc32::default();
        crc.update(&wav[44..]);
        let track = format!(
            "\r\nTrack  {}\r\n\r\n     Copy CRC {:08X}\r\n",
            n + 1,
            crc.value()
        );
        log.push_str(&track);
    }
    log
}

#[test]
fn an_album_that_matches_says_so() {
    let (one, two) = (track(1), track(2));
    let log = log(&[&one, &two]);
    let (_dir, path) = folder(&[("1.wav", &one), ("2.wav", &two), ("a.log", log.as_bytes())]);
    let output = inspect(&[], &[&path]);
    let english = text(&output);
    assert!(english.contains("Matches what was recorded"), "{english}");
    assert!(
        english.contains("a.log: the audio of its 2 tracks"),
        "{english}"
    );
    assert_eq!(output.status.code(), Some(0), "{english}");
    let spanish = text(&inspect(&["--lang", "es-ES"], &[&path]));
    assert!(spanish.contains("Coincide con lo registrado"), "{spanish}");
    assert!(
        spanish.contains("a.log: el audio de sus 2 pistas"),
        "{spanish}"
    );
    // The same folder, file by file and from inside.
    let inside = Command::new(env!("CARGO_BIN_EXE_fauste-inspect"))
        .current_dir(&path)
        .args(["--lang", "en-US", "1.wav", "2.wav"])
        .output()
        .unwrap();
    assert!(text(&inside).contains("a.log"), "{inside:?}");
    // One file by itself is not the album.
    let one = text(&inspect(&[], &[&path.join("1.wav")]));
    assert!(!one.contains("a.log"), "{one}");
}

#[test]
fn a_copied_log_is_noticed_and_gives_exit_code_1() {
    let (one, two) = (track(1), track(2));
    let log = log(&[&track(3), &track(4)]);
    let (_dir, path) = folder(&[("1.wav", &one), ("2.wav", &two), ("a.log", log.as_bytes())]);
    let output = inspect(&["--why"], &[&path]);
    let text = text(&output);
    assert!(text.contains("Differs from what was recorded"), "{text}");
    assert!(text.contains("a.log speaks of other audio"), "{text}");
    assert!(text.contains("another pressing"), "{text}");
    assert_eq!(output.status.code(), Some(1), "{text}");
}

#[test]
fn an_album_without_papers_says_nothing_bad() {
    let (_dir, path) = folder(&[("1.wav", &track(1)), ("2.wav", &track(2))]);
    let output = inspect(&[], &[&path]);
    let text = text(&output);
    assert!(!text.contains("recorded"), "{text}");
    assert_eq!(output.status.code(), Some(0), "{text}");
}

#[test]
fn why_says_how_it_was_mastered_and_nothing_does_without_it() {
    let wav = wav();
    let (_dir, path) = folder(&[("1.wav", &wav[..]), ("2.wav", &wav[..])]);
    let said = text(&inspect(&["--why"], &[&path]));
    assert!(said.contains("How is it mastered?"), "{said}");
    assert!(said.contains("LUFS"), "{said}");
    let said = text(&inspect(&[], &[&path]));
    assert!(
        !said.contains("LUFS") && !said.contains("mastered"),
        "{said}"
    );
}

#[test]
fn an_unknown_language_is_told() {
    let output = inspect(&["--lang", "xx-YY"], &[Path::new("/nowhere")]);
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(
        errors.contains("xx-YY") && errors.contains("es-ES"),
        "{errors}"
    );
    let known = inspect(&["--lang", "es_AR.UTF-8"], &[Path::new("/nowhere")]);
    assert!(known.stderr.is_empty(), "{known:?}");
}

#[cfg(unix)]
#[test]
fn invisible_marks_and_line_separators_are_not_printed() {
    let wav = wav();
    let (_dir, path) = folder(&[("a\u{61c}\u{2028}b.wav", &wav[..])]);
    let text = text(&inspect(&[], &[&path]));
    assert!(text.starts_with("a\u{fffd}\u{fffd}b.wav"), "{text:?}");
}

#[test]
fn damage_in_the_sound_is_worth_a_listen_and_no_error() {
    let mut skips = track(5);
    // 10 ms of silence in the middle.
    skips[80_044..80_044 + 1764].fill(0);
    // And no silence at the end.
    let end = skips.len();
    skips.copy_within(44..4044, end - 4000);
    let (_dir, path) = folder(&[("1.wav", &skips)]);
    let output = inspect(&[], &[&path]);
    let text = text(&output);
    assert!(text.contains("falls to complete silence"), "{text}");
    assert!(
        text.contains("stops suddenly at the end of: 1.wav"),
        "{text}"
    );
    assert_eq!(output.status.code(), Some(0), "{text}");
}
