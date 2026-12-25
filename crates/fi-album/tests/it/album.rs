use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use fi_album::{Album, AlbumTrack, Odd, album, is_whole};
use fi_analysis::{Report, analyze};
use fi_model::{Level, RipVerdict, TrackSums};
use md5::{Digest, Md5};
use tempfile::{TempDir, tempdir};

/// 0.7 s of noise that no other seed gives: less than one part, so that the
/// detectors, which are not tested here, have nothing to do.
fn wav(seed: u32, rate: u32) -> Vec<u8> {
    let mut state = seed * 2 + 1;
    let data: Vec<u8> = (0..rate * 7 / 10 * 4)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect();
    with_header(&data, rate)
}

fn with_header(data: &[u8], rate: u32) -> Vec<u8> {
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    out.extend(rate.to_le_bytes());
    out.extend((rate * 4).to_le_bytes());
    out.extend(b"\x04\0\x10\0data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

struct Disc {
    dir: TempDir,
    tracks: Vec<AlbumTrack>,
}

fn disc_at(seeds: std::ops::RangeInclusive<u32>, rate: u32) -> Disc {
    let dir = tempdir().unwrap();
    let tracks = seeds
        .map(|seed| {
            let path = dir.path().join(format!("{seed:02}.wav"));
            std::fs::write(&path, wav(seed, rate)).unwrap();
            track(path)
        })
        .collect();
    Disc { dir, tracks }
}

fn disc(seeds: std::ops::RangeInclusive<u32>) -> Disc {
    disc_at(seeds, 44_100)
}

fn track(path: PathBuf) -> AlbumTrack {
    let report = analyze(&path, &AtomicBool::new(false)).unwrap().unwrap();
    let report = Some(Arc::new(report));
    AlbumTrack {
        path,
        report,
        is_kept: false,
    }
}

impl Disc {
    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn sums(&self) -> Vec<TrackSums> {
        self.tracks
            .iter()
            .map(|t| t.report.as_ref().unwrap().sums.unwrap())
            .collect()
    }

    /// The log that a rip of this disc would have.
    fn log(&self) -> String {
        let mut log = "Exact Audio Copy V1.6\r\n\r\n".to_owned();
        let sums = self.sums();
        for (n, sums) in sums.iter().enumerate() {
            let is_last = n + 1 == self.tracks.len();
            let sum = match (n, is_last) {
                (0, true) => sums.only,
                (0, false) => sums.first,
                (_, true) => sums.last,
                _ => sums.middle,
            };
            write!(
                log,
                "Track {:2}\r\n\r\n     Copy CRC {:08X}\r\n     Accurately ripped \
                 (confidence {})  [{:08X}]  (AR v2)\r\n\r\n",
                n + 1,
                sums.crc,
                20 + n,
                sum.v2,
            )
            .unwrap();
        }
        log
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.path().join(name), text).unwrap();
    }

    fn album(&self) -> Album {
        album(self.path(), &self.tracks, &AtomicBool::new(false)).unwrap()
    }

    fn verdicts(&self) -> Vec<RipVerdict> {
        let papers = self.album().papers;
        papers
            .into_iter()
            .map(|p| p.result.unwrap().verdict)
            .collect()
    }
}

#[test]
fn a_disc_matches_its_own_log() {
    let disc = disc(1..=3);
    disc.write("a.log", &disc.log());
    let album = disc.album();
    let result = album.papers[0].result.as_ref().unwrap();
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!(result.confidence, Some(20));
}

#[test]
fn a_log_of_another_album_does_not_belong() {
    let disc = disc(1..=3);
    disc.write("a.log", &self::disc(4..=6).log());
    assert_eq!(disc.verdicts(), [RipVerdict::OtherAudio]);
}

#[test]
fn two_discs_keep_their_own_logs() {
    let both = disc(1..=5);
    both.write("disc 1.log", &disc(1..=2).log());
    both.write("disc 2.log", &disc(3..=5).log());
    let album = both.album();
    for paper in &album.papers {
        let result = paper.result.as_ref().unwrap();
        assert_eq!(result.verdict, RipVerdict::Matches);
        assert!(result.extra.is_empty(), "the other log speaks of them");
    }
    assert!(!album.differs());
}

#[test]
fn a_high_resolution_album_has_nothing_to_compare() {
    let high = disc_at(1..=2, 96_000);
    high.write("a.log", &disc(1..=2).log());
    assert_eq!(high.verdicts(), [RipVerdict::NothingToCompare]);
}

#[test]
fn the_sum_of_a_whole_disc_is_that_of_its_tracks_together() {
    let disc = disc(1..=3);
    let mut crc = fi_dsp::Crc32::default();
    for track in &disc.tracks {
        crc.update(&std::fs::read(&track.path).unwrap()[44..]);
    }
    let log = |crc: u32| format!("Someone / Album\r\n\r\n     Copy CRC {crc:08X}\r\n");
    disc.write("a.log", &log(crc.value()));
    assert_eq!(disc.verdicts(), [RipVerdict::Matches]);
    disc.write("a.log", &log(!crc.value()));
    assert_eq!(disc.verdicts(), [RipVerdict::DiscDiffers]);
}

#[test]
fn silence_before_the_first_track_is_allowed_for() {
    let disc = disc(1..=2);
    let mut crc = fi_dsp::Crc32::default();
    crc.update(&[0; 37 * 2352]);
    for track in &disc.tracks {
        crc.update(&std::fs::read(&track.path).unwrap()[44..]);
    }
    let log = format!(
        "Someone / Album\n\n\
         \x20       1  |  0:00.37 |  0:01.00  |        37  |      111  \n\
         \x20       2  |  0:01.37 |  0:01.00  |       112  |      186  \n\n\
         \x20    Copy CRC {:08X}\n",
        crc.value()
    );
    disc.write("a.log", &log);
    assert_eq!(disc.verdicts(), [RipVerdict::Matches]);
}

#[test]
fn sums_of_files_are_checked() {
    let disc = disc(1..=2);
    let md5 = |path: &Path| -> String {
        let hash = Md5::digest(std::fs::read(path).unwrap());
        hash.iter().map(|byte| format!("{byte:02x}")).collect()
    };
    let one = md5(&disc.tracks[0].path);
    let two = md5(&disc.tracks[1].path);
    disc.write(
        "a.md5",
        &format!("{one} *Album\\01.WAV\n{two} *02.wav\n{one} *cover.jpg\n"),
    );
    assert_eq!(disc.verdicts(), [RipVerdict::Matches]);
    disc.write(
        "a.md5",
        &format!("{one} *01.wav\n{one} *02.wav\n{one} *03.wav\n"),
    );
    let album = disc.album();
    let result = album.papers[0].result.as_ref().unwrap();
    assert_eq!(result.verdict, RipVerdict::Differs);
    assert_eq!(result.differing, [1]);
    assert_eq!(result.missing.len(), 1);
}

#[test]
fn the_log_of_something_else_is_left_out() {
    let disc = disc(1..=1);
    disc.write("install.log", "All went well.\n");
    assert!(disc.album().papers.is_empty());
}

#[test]
fn a_cancelled_reading_gives_no_album() {
    let disc = disc(1..=1);
    disc.write("a.md5", "00112233445566778899aabbccddeeff *01.wav\n");
    let cancelled = album(disc.path(), &disc.tracks, &AtomicBool::new(true));
    assert!(cancelled.is_none());
}

#[test]
fn the_odd_track_is_named() {
    let mut disc = disc(1..=4);
    let path = disc.path().join("05.wav");
    std::fs::write(&path, wav(5, 48_000)).unwrap();
    disc.tracks.push(track(path));
    let change = |track: &mut AlbumTrack, level| {
        let mut report: Report = track.report.as_deref().unwrap().clone();
        report.lossy_origin = level;
        track.report = Some(Arc::new(report));
    };
    for track in &mut disc.tracks {
        change(track, Level::NoIndications);
    }
    change(&mut disc.tracks[1], Level::AlmostCertain);
    let odd = disc.album().coherence.odd;
    assert_eq!(
        odd,
        [(Odd::SampleRate, vec![4]), (Odd::LossyOrigin, vec![1])]
    );
    // Half and half: neither is the odd one.
    for track in &mut disc.tracks[2..] {
        change(track, Level::Suspicious);
    }
    change(&mut disc.tracks[4], Level::NoIndications);
    let odd = disc.album().coherence.odd;
    assert_eq!(odd, [(Odd::SampleRate, vec![4])]);
}

#[test]
fn a_file_that_cannot_be_opened_is_not_one_that_differs() {
    let mut disc = disc(1..=3);
    disc.write("a.log", &disc.log());
    disc.tracks[1].report = None;
    let album = disc.album();
    let result = album.papers[0].result.as_ref().unwrap();
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!(result.not_compared, [1]);
}

#[test]
fn files_that_change_are_not_audio_that_differs() {
    let disc = disc(1..=2);
    disc.write("a.sfv", "01.wav 00000000\n");
    let album = disc.album();
    assert!(album.papers[0].is_of_files);
    assert!(!album.differs());
    disc.write("b.log", &self::disc(4..=5).log());
    assert!(disc.album().differs());
}

#[test]
fn part_of_a_folder_is_not_an_album() {
    let disc = disc(1..=2);
    disc.write("cover.jpg", "x");
    assert!(is_whole(disc.path(), &disc.tracks));
    assert!(!is_whole(disc.path(), &disc.tracks[..1]));
}

#[test]
fn a_disc_in_one_file_is_not_accused() {
    let three = disc(1..=3);
    let dir = tempdir().unwrap();
    let mut data = Vec::new();
    for track in &three.tracks {
        data.extend(&std::fs::read(&track.path).unwrap()[44..]);
    }
    let path = dir.path().join("album.wav");
    std::fs::write(&path, with_header(&data, 44_100)).unwrap();
    std::fs::write(dir.path().join("a.log"), three.log()).unwrap();
    let tracks = [track(path)];
    let album = album(dir.path(), &tracks, &AtomicBool::new(false)).unwrap();
    let result = album.papers[0].result.as_ref().unwrap();
    assert_eq!(result.verdict, RipVerdict::NotFound);
    assert!(!album.differs());
}

#[test]
fn two_logs_in_one_file_are_both_read() {
    let first = disc(1..=4);
    first.write("a.log", &(first.log() + &disc(5..=7).log()));
    let album = first.album();
    let result = album.papers[0].result.as_ref().unwrap();
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!(result.matched, [0, 1, 2, 3]);
    assert!(result.differing.is_empty());
    let both = disc(1..=7);
    both.write("a.log", &(first.log() + &disc(5..=7).log()));
    let album = both.album();
    let result = album.papers[0].result.as_ref().unwrap();
    assert_eq!(result.matched.len(), 7);
    assert!(result.extra.is_empty() && result.missing.is_empty());
}

#[test]
fn sums_of_two_discs_with_the_same_names_are_told_apart() {
    let disc = disc(1..=2);
    let md5 = |n: usize| -> String {
        let hash = Md5::digest(std::fs::read(&disc.tracks[n].path).unwrap());
        hash.iter().map(|byte| format!("{byte:02x}")).collect()
    };
    let other = "00112233445566778899aabbccddeeff";
    let (one, two) = (md5(0), md5(1));
    let list =
        format!("{one} *CD1/01.wav\n{two} *CD1/02.wav\n{other} *CD2/01.wav\n{other} *CD2/02.wav\n");
    disc.write("a.md5", &list);
    let album = disc.album();
    let result = album.papers[0].result.as_ref().unwrap();
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!(result.matched, [0, 1]);
    // None of the two is right, and which one it should be is not known.
    let list = format!("{other} *CD1/01.wav\n{other} *CD2/01.wav\n{two} *02.wav\n{two} *02.wav\n");
    disc.write("a.md5", &list);
    let album = disc.album();
    let result = album.papers[0].result.as_ref().unwrap();
    assert_eq!(
        (&result.matched, &result.not_compared),
        (&vec![1], &vec![0])
    );
}

#[test]
fn a_list_of_sums_in_any_order_accuses_no_audio() {
    let disc = disc(1..=1);
    let hash = Md5::digest(std::fs::read(&disc.tracks[0].path).unwrap());
    let hash: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    disc.write("a.md5", &format!("01.wav {hash}\n"));
    assert_eq!(disc.verdicts(), [RipVerdict::Matches]);
    disc.write("a.md5", "01.wav 00112233445566778899aabbccddeeff\n");
    assert!(!disc.album().differs());
}

#[test]
fn d9_a_track_cut_at_the_end_is_named_unless_the_next_goes_on() {
    let mut disc = disc(1..=2);
    // Noise up to the very end, then a track that starts with it.
    assert_eq!(disc.album().cut_at_end, [1]);
    let mut quiet = wav(3, 44_100);
    quiet[44..44 + 4000].fill(0);
    std::fs::write(&disc.tracks[1].path, quiet).unwrap();
    disc.tracks[1] = track(disc.tracks[1].path.clone());
    assert_eq!(disc.album().cut_at_end, [0, 1]);
    // Nothing is known of the start of a lossy one, or one that did not open.
    let report = disc.tracks[1].report.clone().unwrap();
    let report = fi_analysis::Report {
        damage: None,
        ..(*report).clone()
    };
    disc.tracks[1].report = Some(report.into());
    assert!(disc.album().cut_at_end.is_empty());
    disc.tracks[1].report = None;
    assert!(disc.album().cut_at_end.is_empty());
}

#[test]
fn tracks_are_taken_in_the_order_of_their_names() {
    let mut disc = disc(1..=3);
    disc.tracks.reverse();
    let album = disc.album();
    let names: Vec<_> = album.tracks.iter().map(|t| t.path.file_name()).collect();
    assert_eq!(
        names,
        ["01.wav", "02.wav", "03.wav"].map(|n| Some(n.as_ref()))
    );
}

#[test]
fn a_damaged_flac_is_not_the_audio_of_its_list() {
    let fixture = "../fi-decode/tests/fixtures/tone16.flac";
    let whole = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture)).unwrap();
    let mut hurt = whole.clone();
    let middle = hurt.len() / 2;
    hurt[middle..middle + 40].fill(0);
    let dir = tempdir().unwrap();
    let mut list = String::new();
    // Both state the same sum in their header.
    let sum: String = whole[26..42].iter().map(|b| format!("{b:02x}")).collect();
    let tracks = [("1.flac", whole), ("2.flac", hurt)].map(|(name, bytes)| {
        writeln!(list, "{name}:{sum}").unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        track(path)
    });
    std::fs::write(dir.path().join("a.ffp"), list).unwrap();
    let album = album(dir.path(), &tracks, &AtomicBool::new(false)).unwrap();
    let found = album.papers[0].result.as_ref().unwrap();
    assert_eq!(found.matched, [0]);
    assert_eq!(found.differing, [1]);
    assert_eq!(found.verdict, RipVerdict::Differs);
}

#[test]
fn a_list_of_one_damaged_flac_is_not_of_other_audio() {
    let fixture = "../fi-decode/tests/fixtures/tone16.flac";
    let mut hurt = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture)).unwrap();
    let sum: String = hurt[26..42].iter().map(|b| format!("{b:02x}")).collect();
    let middle = hurt.len() / 2;
    hurt[middle..middle + 40].fill(0);
    let dir = tempdir().unwrap();
    let path = dir.path().join("1.flac");
    std::fs::write(&path, hurt).unwrap();
    std::fs::write(dir.path().join("a.ffp"), format!("1.flac:{sum}\n")).unwrap();
    let album = album(dir.path(), &[track(path)], &AtomicBool::new(false)).unwrap();
    let found = album.papers[0].result.as_ref().unwrap();
    assert_eq!(found.differing, [0]);
    assert_eq!(found.verdict, RipVerdict::Differs);
}
