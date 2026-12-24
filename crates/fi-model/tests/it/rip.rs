use fi_model::{
    ArEntry, ArSum, ArVersion, Comparison, PaperTrack, RipVerdict, TrackSums, compare_tracks,
};

/// Sums that no other track has.
fn sums(track: u32) -> TrackSums {
    let sum = |place: u32| ArSum {
        v1: track * 1000 + place,
        v2: track * 1000 + place + 1,
    };
    TrackSums {
        frames: 1_000_000,
        crc: track * 1000 + 500,
        crc_without_nulls: track * 1000 + 501,
        bytes_without_nulls: 4_000_000,
        middle: sum(10),
        first: sum(20),
        last: sum(30),
        only: sum(40),
    }
}

fn album(tracks: std::ops::RangeInclusive<u32>) -> Vec<Option<TrackSums>> {
    tracks.map(|track| Some(sums(track))).collect()
}

fn paper(tracks: std::ops::RangeInclusive<u32>) -> Vec<PaperTrack> {
    let entry = |sum| ArEntry {
        sum,
        version: Some(ArVersion::V1),
        confidence: Some(sum),
    };
    tracks
        .map(|number| PaperTrack {
            number,
            crc: Some(sums(number).crc),
            accuraterip: vec![entry(sums(number).middle.v1)],
            ..PaperTrack::default()
        })
        .collect()
}

/// Without other papers in the folder.
fn compare(album: &[Option<TrackSums>], paper: &[PaperTrack]) -> Comparison {
    compare_tracks(album, paper, &[])
}

#[test]
fn a1_every_track_is_what_the_paper_says() {
    let result = compare(&album(1..=3), &paper(1..=3));
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!(result.matched, [0, 1, 2]);
    // In any order, since they are known by their audio.
    let mut mixed = album(1..=3);
    mixed.reverse();
    assert_eq!(compare(&mixed, &paper(1..=3)).verdict, RipVerdict::Matches);
    // One sum that matches is enough.
    let mut other = paper(1..=3);
    other[0].crc = Some(1);
    assert_eq!(compare(&album(1..=3), &other).verdict, RipVerdict::Matches);
}

#[test]
fn a2_the_track_that_differs_is_named() {
    let mut album = album(1..=3);
    album[1] = Some(sums(77));
    let result = compare(&album, &paper(1..=3));
    assert_eq!(result.verdict, RipVerdict::Differs);
    assert_eq!(result.differing, [1]);
    assert_eq!((result.missing, result.extra), (vec![], vec![]));
}

#[test]
fn a3_a_log_of_other_audio_does_not_belong() {
    for tracks in [11..=13, 11..=15] {
        let result = compare(&album(1..=3), &paper(tracks));
        assert_eq!(result.verdict, RipVerdict::OtherAudio);
    }
}

#[test]
fn a4_missing_and_extra_tracks_are_not_differences() {
    let result = compare(&album(1..=3), &paper(1..=5));
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!(result.missing, [4, 5]);
    let result = compare(&album(1..=5), &paper(1..=3));
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!(result.extra, [3, 4]);
    // A track that was not read whole is not one that differs, nor missing.
    let mut album = album(1..=3);
    album[1] = None;
    let result = compare(&album, &paper(1..=3));
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!(result.not_compared, [1]);
    assert!(result.missing.is_empty() && result.differing.is_empty());
}

#[test]
fn a5_nothing_to_compare_is_neutral() {
    let nothing = RipVerdict::NothingToCompare;
    assert_eq!(compare(&[None, None], &paper(1..=2)).verdict, nothing);
    assert_eq!(compare(&album(1..=2), &[]).verdict, nothing);
    let empty = [PaperTrack {
        number: 1,
        ctdb: Some(100),
        ..PaperTrack::default()
    }];
    let result = compare(&album(1..=1), &empty);
    assert_eq!(result.verdict, nothing);
}

#[test]
fn a6_the_confidence_is_the_lowest_of_all() {
    let all = compare(&album(1..=3), &paper(1..=3));
    assert_eq!(all.confidence, Some(sums(1).middle.v1));
    // One track that nobody else had, and none is said.
    let mut other = paper(1..=3);
    other[2].accuraterip[0].confidence = None;
    assert_eq!(compare(&album(1..=3), &other).confidence, None);
}

#[test]
fn a_sum_counts_for_its_own_version_only() {
    let mut track = paper(1..=1);
    track[0].crc = None;
    track[0].accuraterip[0].sum = sums(1).last.v2;
    let same = |track: &[PaperTrack]| compare(&album(1..=1), track).verdict == RipVerdict::Matches;
    assert!(!same(&track));
    track[0].accuraterip[0].version = None;
    assert!(same(&track));
    track[0].accuraterip[0].version = Some(ArVersion::V2);
    assert!(same(&track));
}

#[test]
fn a_track_is_only_accused_when_its_neighbours_fix_its_place() {
    // Track 3 of the paper is missing, and there is one more at the end.
    let mut album = album(1..=6);
    album.remove(2);
    let result = compare(&album, &paper(1..=5));
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!((result.missing, result.extra), (vec![3], vec![4]));
    // The last of a first disc is missing, and a second disc follows.
    let mut both = self::album(1..=2);
    both.extend(self::album(21..=23));
    let result = compare(&both, &paper(1..=3));
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert_eq!((result.missing, result.extra), (vec![3], vec![2, 3, 4]));
}

#[test]
fn a_track_that_another_paper_knows_is_not_accused() {
    let both = album(1..=4);
    let result = compare_tracks(&both, &paper(1..=2), &[2, 3]);
    assert_eq!(result.verdict, RipVerdict::Matches);
    assert!(result.extra.is_empty());
    // The log of a disc that is not here.
    let result = compare_tracks(&both[..2], &paper(31..=32), &[0, 1]);
    assert_eq!(result.verdict, RipVerdict::OtherAudio);
    assert!(result.differing.is_empty());
}
