use fi_model::{Level, RipVerdict};
use fi_text::{LOCALES, Texts, printable};

use crate::album::{album, paper, result};
use crate::explain::{lossy, report};

#[test]
fn a_report_has_the_result_its_reasons_and_its_limits() {
    let found = lossy(Level::AlmostCertain);
    for locale in LOCALES {
        let texts = Texts::new(locale.tag);
        let said = texts.track_report("a.flac", &found, false, None);
        let explanation = texts.explain(&found);
        let mut lines = said.lines();
        assert_eq!(lines.next(), Some("a.flac"));
        assert_eq!(lines.next(), Some(texts.format(&found.info).as_str()));
        assert!(said.contains(&explanation.headline));
        assert!(said.contains(&texts.integrity(&found)));
        assert!(explanation.summary.iter().all(|line| said.contains(line)));
        let sections = texts.sections(&explanation);
        assert!(sections.len() >= 4, "{sections:?}");
        for (heading, lines) in sections {
            assert!(!lines.is_empty(), "{heading}");
            assert!(said.contains(&format!("\n{heading}\n")), "{heading}");
            for line in lines {
                assert!(said.contains(&format!("\n- {line}\n")), "{line}");
            }
        }
        assert!(explanation.limits.iter().all(|line| said.contains(line)));
        for (name, value) in texts.figures(&found) {
            assert!(said.contains(&format!("\n- {name}: {value}\n")), "{name}");
        }
        let last = said.lines().last().unwrap();
        assert!(last.contains(env!("CARGO_PKG_VERSION")), "{last}");
        assert!(last.contains("Fauste Audio Inspector"), "{last}");
        assert!(said.ends_with('\n'));
    }
}

#[test]
fn a_name_cannot_forge_a_line() {
    let texts = Texts::new("en-US");
    let said = texts.track_report("a\nNo indications\r\u{202e}.flac", &report(), false, None);
    let first = said.lines().next().unwrap();
    assert_eq!(first, "a\u{fffd}No indications\u{fffd}\u{fffd}.flac");
    assert_eq!(printable("Añb 日本.flac"), "Añb 日本.flac");
}

#[test]
fn an_album_has_all_of_its_tracks() {
    let texts = Texts::new("en-US");
    let mut of = album(vec![paper("a.log", result(RipVerdict::Matches))]);
    of.tracks[1].report = Some(std::sync::Arc::new(lossy(Level::Suspicious)));
    of.tracks[2].report = None;
    let said = texts.album_report("disc", &of);
    let explanation = texts.explain_album(&of).unwrap();
    assert_eq!(said.lines().next(), Some("disc"));
    assert!(said.contains(&explanation.headline));
    assert!(explanation.lines.iter().all(|line| said.contains(line)));
    assert!(explanation.notes.iter().all(|line| said.contains(line)));
    // Each one once in the list at the top, and again above its own part.
    for n in 1..=12 {
        let name = format!("{n:02}.flac");
        let times = if n == 3 { 1 } else { 2 };
        assert_eq!(said.matches(&name).count(), times, "{name}");
    }
    assert!(said.contains("02.flac: Suspicious"), "{said}");
    assert!(said.contains("03.flac: Not analysed"), "{said}");
    assert!(!said.contains("/music"), "a path tells more than was asked");
    // The version once, at the end.
    assert_eq!(said.matches("Fauste Audio Inspector").count(), 1);
}

#[test]
fn an_album_with_nothing_to_say_still_has_its_tracks() {
    let texts = Texts::new("en-US");
    let said = texts.album_report("disc", &album(vec![]));
    assert!(said.contains("12.flac: "), "{said}");
}

#[test]
fn a_report_of_a_track_has_what_was_found_about_its_album() {
    let texts = Texts::new("en-US");
    let of = album(vec![paper("a.log", result(RipVerdict::OtherAudio))]);
    let said = texts.track_report("01.flac", &report(), false, Some(&of));
    let explanation = texts.explain_album(&of).unwrap();
    assert!(said.contains("\nIts album\n"), "{said}");
    assert!(said.contains(&explanation.headline), "{said}");
    let mut lines = explanation.lines.iter().chain(&explanation.notes);
    assert!(lines.all(|line| said.contains(line)), "{said}");
    // An album with nothing to say has no part.
    let said = texts.track_report("01.flac", &report(), false, Some(&album(vec![])));
    assert!(!said.contains("Its album"), "{said}");
}

#[test]
fn a_result_of_another_time_says_so() {
    let kept = "Integrity: Intact, the last time it was read";
    let texts = Texts::new("en-US");
    let said = texts.track_report("a.flac", &report(), true, None);
    assert!(said.contains(kept), "{said}");
    let said = texts.track_report("a.flac", &report(), false, None);
    assert!(said.contains("Integrity: Intact\n"), "{said}");
    let mut of = album(vec![]);
    of.tracks[4].is_kept = true;
    assert_eq!(texts.album_report("disc", &of).matches(kept).count(), 1);
}
