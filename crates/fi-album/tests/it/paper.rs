use std::path::Path;

use fi_album::{FileHash, Paper, PaperError, parse, read_paper};
use fi_model::{ArEntry, ArVersion};
use proptest::prelude::*;
use tempfile::tempdir;

fn paper(name: &str, text: &str) -> Paper {
    parse(Path::new(name), text.replace('\n', "\r\n").as_bytes()).unwrap()
}

const LOG: &str = "\
Exact Audio Copy V1.6 from 23. October 2020

Someone / Album 2

TOC of the extracted CD

     Track |   Start  |  Length  | Start sector | End sector
        1  |  0:00.00 |  4:00.00 |         0    |    17999
        2  |  4:00.00 |  3:00.00 |     18000    |    31499

Track  1

     Filename C:\\Music\\01 - Somewhere.wav

     Peak level 98.8 %
     Test CRC 11111111
     Copy CRC 656D11A9
     Accurately ripped (confidence 17)  [91658A66]  (AR v1)
     Copy OK

Track  2

     Filename C:\\Music\\02 - CRC DEADBEEF.wav

     Copy CRC 0B1C2D3E
     Cannot be verified as accurate (confidence 5)  [61B3E74B], AccurateRip returned [12345678]  (AR v2)
     Copy OK

All tracks accurately ripped

==== Log checksum 656D11A9656D11A9656D11A9656D11A9656D11A9656D11A9656D11A9656D11A9 ====
";

#[test]
fn a_log_gives_the_sums_of_each_track() {
    let paper = paper("a.log", LOG);
    assert_eq!(paper.disc_crc, None);
    let numbers: Vec<u32> = paper.tracks.iter().map(|t| t.number).collect();
    assert_eq!(numbers, [1, 2]);
    // From the table of contents, in frames.
    assert_eq!(paper.tracks[0].frames, Some(18_000 * 588));
    // The copy is the last of the two.
    assert_eq!(paper.tracks[0].crc, Some(0x656d_11a9));
    assert_eq!(paper.tracks[1].crc, Some(0x0b1c_2d3e));
    let first = ArEntry {
        sum: 0x9165_8a66,
        version: Some(ArVersion::V1),
        confidence: Some(17),
    };
    assert_eq!(paper.tracks[0].accuraterip, [first]);
    // What the disc gave, and no confidence, since nobody else had it.
    let second = ArEntry {
        sum: 0x61b3_e74b,
        version: Some(ArVersion::V2),
        confidence: None,
    };
    assert_eq!(paper.tracks[1].accuraterip, [second]);
}

const RUSSIAN: &str = "\
Exact Audio Copy V1.0 beta 3 from 29. August 2011

Трек  1

     Имя файла C:\\01.wav

     CRC теста 656D11A9
     CRC копии 656D11A9
     Копирование... OK

Трек 12

     CRC копии 0B1C2D3E
";

#[test]
fn a_log_is_read_in_any_language() {
    let expected = [(1, Some(0x656d_11a9)), (12, Some(0x0b1c_2d3e))];
    let sums = |paper: &Paper| -> Vec<(u32, Option<u32>)> {
        paper.tracks.iter().map(|t| (t.number, t.crc)).collect()
    };
    assert_eq!(sums(&paper("a.log", RUSSIAN)), expected);
    // UTF-16 with its mark, in both orders.
    for little in [true, false] {
        let units = std::iter::once(0xfeff).chain(RUSSIAN.encode_utf16());
        let bytes: Vec<u8> = units
            .flat_map(|unit| {
                if little {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                }
            })
            .collect();
        assert_eq!(sums(&parse(Path::new("a.log"), &bytes).unwrap()), expected);
    }
    // An old code page, whose letters come out as others.
    let page: Vec<u8> = RUSSIAN
        .chars()
        .map(|c| {
            if c.is_ascii() {
                c as u8
            } else {
                0xc0 + (c as u32 % 32) as u8
            }
        })
        .collect();
    assert_eq!(sums(&parse(Path::new("a.log"), &page).unwrap()), expected);
}

#[test]
fn one_crc_is_that_of_the_disc() {
    let log = "\
Someone / Album

Range status and errors

Selected range

     Filename C:\\Album.wav
     Peak level 100.0 %
     Test CRC 656D11A9
     Copy CRC 656D11A9
     Copy OK

AccurateRip summary

Track  1  accurately ripped (confidence 17)  [91658A66]  (AR v1)
Track  2  accurately ripped (confidence 16)  [61B3E74B]  (AR v1)

All tracks accurately ripped
";
    let paper = paper("a.log", log);
    assert_eq!(paper.disc_crc, Some(0x656d_11a9));
    assert_eq!(paper.tracks.len(), 2);
    assert_eq!(paper.tracks[0].crc, None);
    assert_eq!(paper.tracks[1].accuraterip[0].sum, 0x61b3_e74b);
    assert_eq!(paper.tracks[1].accuraterip[0].confidence, Some(16));
}

#[test]
fn another_common_log_is_read() {
    let log = "\
X Lossless Decoder version 20210101 (154.0)

Track 01
    Filename : /Music/01.flac

    CRC32 hash (test run)  : 11111111
    CRC32 hash             : 656D11A9
    CRC32 hash (skip zero) : 6BE91856
    AccurateRip v1 signature : 91658A66
        ->Accurately ripped (v1+v2, confidence 17/50)
    AccurateRip v2 signature : 45DEAFB0
        ->Accurately ripped (v1+v2, confidence 17/50)
";
    let paper = paper("a.log", log);
    let track = &paper.tracks[0];
    assert_eq!(track.crc, Some(0x656d_11a9));
    assert_eq!(track.crc_without_nulls, Some(0x6be9_1856));
    let sums: Vec<_> = track
        .accuraterip
        .iter()
        .map(|e| (e.version, e.sum))
        .collect();
    assert_eq!(
        sums,
        [
            (Some(ArVersion::V1), 0x9165_8a66),
            (Some(ArVersion::V2), 0x45de_afb0)
        ]
    );
}

const ACCURIP: &str = "\
[Verification log; Date: 15/01/2024 12:24:40; Version: 2.2.5]
[CTDB TOCID: AAAAAAAAAAAAAAAAAAAAAAAAAAA-] found.
Track | CTDB Status
  1   | (137/139) Accurately ripped
  2   | ( 86/139) Accurately ripped, or (31/139) differs in 1084 samples
[AccurateRip ID: 00000001-00000002-00000003] found.
Track   [  CRC   |   V2   ] Status
 01     [91658a66|45deafb0] (17+21/50) Accurately ripped
 02     [61b3e74b|be2ef1a7] (00+00/50) No match
Offsetted by 646:
 01     [e9e1d482] (05/50) Accurately ripped
 02     [d6e5833d] (05/50) Accurately ripped

Track Peak [ CRC32  ] [W/O NULL] 
 --   98,8 [656D11A9] [6BE91856]           
 01   98,8 [03B6B6CD] [66B54325]           
 02   98,8 [A44A7913] [D37F33DD]           
";

#[test]
fn a_verification_file_gives_every_sum() {
    let paper = paper("a.accurip", ACCURIP);
    assert_eq!(paper.disc_crc, Some(0x656d_11a9));
    assert_eq!(paper.disc_crc_without_nulls, Some(0x6be9_1856));
    assert_eq!(paper.tracks.len(), 2);
    let track = &paper.tracks[0];
    assert_eq!(track.crc, Some(0x03b6_b6cd));
    assert_eq!(track.crc_without_nulls, Some(0x66b5_4325));
    assert_eq!(track.ctdb, Some(137));
    // Those of other pressings are not those of this audio.
    let entries: Vec<_> = track
        .accuraterip
        .iter()
        .map(|e| (e.version, e.sum, e.confidence))
        .collect();
    assert_eq!(
        entries,
        [
            (Some(ArVersion::V1), 0x9165_8a66, Some(38)),
            (Some(ArVersion::V2), 0x45de_afb0, Some(38))
        ]
    );
    assert_eq!(paper.tracks[1].accuraterip[0].confidence, None);
}

#[test]
fn only_rips_that_were_the_same_are_counted() {
    let differs = ACCURIP.replace(
        "(137/139) Accurately ripped",
        "(139/139) Differs in 421 samples",
    );
    assert_eq!(paper("a.accurip", &differs).tracks[0].ctdb, None);
}

#[test]
fn a_log_in_nested_form_is_read() {
    let log = "\
Log created by: whipper 0.10.0 (internal logger)

TOC:
  1:
    Start: 00:00:00
    Length: 00:04:00

Tracks:
  1:
    Filename: ./01.flac
    Test CRC: 11111111
    Copy CRC: 656D11A9
    AccurateRip v1:
      Result: Found, exact match
      Confidence: 14
      Local CRC: 95E6A189
      Remote CRC: 95E6A189
    Status: Copy OK
  2:
    Filename: ./02.flac
    Copy CRC: 0B1C2D3E

SHA-256 hash: 00
";
    let paper = paper("a.log", log);
    let sums: Vec<_> = paper.tracks.iter().map(|t| (t.number, t.crc)).collect();
    assert_eq!(sums, [(1, Some(0x656d_11a9)), (2, Some(0x0b1c_2d3e))]);
    assert_eq!(paper.disc_crc, None);
}

#[test]
fn checksums_of_files_are_read() {
    let md5 = "; made by hand\n00112233445566778899aabbccddeeff *01 - A song.flac\n";
    let files = paper("a.md5", md5).files;
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].name, "01 - A song.flac");
    let hash = std::array::from_fn(|n| n as u8 * 0x11);
    assert_eq!(files[0].hash, FileHash::Md5(hash));
    // The sum of the audio, by its shape: the name comes first.
    let ffp = "01 - A: song.flac:00112233445566778899aabbccddeeff\n";
    for name in ["a.ffp", "a.md5", "a.txt"] {
        let files = paper(name, ffp).files;
        assert_eq!(files[0].name, "01 - A: song.flac");
        assert_eq!(files[0].hash, FileHash::AudioMd5(hash));
    }
    let files = paper("a.sfv", "; x\n01 - A song.flac 656D11A9\n").files;
    assert_eq!(files[0].name, "01 - A song.flac");
    assert_eq!(files[0].hash, FileHash::Crc32(0x656d_11a9));
}

#[test]
fn a_huge_or_binary_paper_is_refused() {
    let dir = tempdir().unwrap();
    let huge = dir.path().join("a.log");
    std::fs::File::create(&huge)
        .unwrap()
        .set_len(5 << 20)
        .unwrap();
    assert!(matches!(read_paper(&huge), Err(PaperError::TooLarge)));
    let path = dir.path().join("b.log");
    std::fs::write(&path, b"\x7fELF\0\0\0\x01").unwrap();
    assert!(matches!(read_paper(&path), Err(PaperError::NotText)));
    // A text that holds no sum, such as the log of an installer.
    std::fs::write(&path, "Everything went well.\n").unwrap();
    assert!(matches!(read_paper(&path), Err(PaperError::NoSums)));
    let missing = dir.path().join("c.log");
    assert!(matches!(read_paper(&missing), Err(PaperError::Io(_))));
}

proptest! {
    #[test]
    fn any_bytes_give_a_paper_or_an_error(bytes: Vec<u8>, kind in 0usize..5) {
        let name = ["a.log", "a.accurip", "a.md5", "a.ffp", "a.sfv"][kind];
        let _ = parse(Path::new(name), &bytes);
    }

    #[test]
    fn any_change_to_a_paper_gives_a_paper_or_an_error(
        at in 0usize..1000, text in ".{0,12}", log: bool,
    ) {
        let (name, whole) = if log { ("a.log", LOG) } else { ("a.accurip", ACCURIP) };
        let mut whole: Vec<char> = whole.chars().collect();
        let at = at.min(whole.len());
        whole.splice(at..at, text.chars());
        let whole: String = whole.into_iter().collect();
        let _ = parse(Path::new(name), whole.as_bytes());
    }
}
