use fi_dsp::{Crc32, RipSums, crc32_combine, crc32_of_zeros};
use fi_model::{ArSum, TrackSums};

use crate::noise;

fn crc(bytes: &[u8]) -> u32 {
    let mut crc = Crc32::default();
    crc.update(bytes);
    crc.value()
}

/// CD frames, some of them silent.
fn frames(seed: u64, len: usize) -> Vec<[i16; 2]> {
    let noise = noise(seed, len * 2);
    let mut frames: Vec<[i16; 2]> = noise
        .chunks(2)
        .map(|pair| [(pair[0] * 5_000.0) as i16, (pair[1] * 5_000.0) as i16])
        .collect();
    for (n, frame) in frames.iter_mut().enumerate() {
        match n % 7 {
            0 => *frame = [0, 0],
            1 => frame[0] = 0,
            _ => {}
        }
    }
    frames
}

fn bytes(frames: &[[i16; 2]]) -> Vec<u8> {
    let samples = frames.iter().flatten();
    samples.flat_map(|sample| sample.to_le_bytes()).collect()
}

fn sums(frames: &[[i16; 2]]) -> TrackSums {
    let mut sums = RipSums::default();
    for frame in frames {
        sums.add(*frame);
    }
    sums.finish()
}

/// AccurateRip as it is defined: each frame, as one number, times its
/// position from 1. The first track of a disc leaves out its first 2939
/// frames, and the last its last 2940.
fn accuraterip(frames: &[[i16; 2]], first: bool, last: bool) -> ArSum {
    let len = frames.len();
    let from = if first { 2940 } else { 1 };
    let to = if last { len.saturating_sub(2940) } else { len };
    let (mut v1, mut v2) = (0u32, 0u32);
    for (n, [left, right]) in frames.iter().enumerate() {
        let position = n + 1;
        if position < from || position > to {
            continue;
        }
        let value = u32::from(*left as u16) | u32::from(*right as u16) << 16;
        let product = u64::from(value) * position as u64;
        v1 = v1.wrapping_add(product as u32);
        v2 = v2
            .wrapping_add(product as u32)
            .wrapping_add((product >> 32) as u32);
    }
    ArSum { v1, v2 }
}

#[test]
fn crc_of_the_standard_check_value() {
    assert_eq!(crc(b"123456789"), 0xcbf4_3926);
    assert_eq!(crc(b""), 0);
}

#[test]
fn a_crc_does_not_depend_on_the_blocks() {
    let data = bytes(&frames(1, 1000));
    for size in [1, 3, 4, 5, 64] {
        let mut crc32 = Crc32::default();
        data.chunks(size).for_each(|block| crc32.update(block));
        assert_eq!(crc32.value(), crc(&data), "{size}");
        assert_eq!(crc32.len(), data.len() as u64);
    }
}

#[test]
fn combined_crcs_are_those_of_the_whole() {
    let data = bytes(&frames(2, 5000));
    for at in [0, 1, 4, 777, 19_999, 20_000] {
        let (a, b) = data.split_at(at);
        assert_eq!(crc32_combine(crc(a), crc(b), b.len() as u64), crc(&data));
    }
}

#[test]
fn the_crc_of_zeros() {
    for len in [0, 1, 2352, 10_001] {
        assert_eq!(crc32_of_zeros(len), crc(&vec![0; len as usize]));
    }
}

#[test]
fn a_rip_has_the_crc_of_its_samples() {
    let frames = frames(3, 9_000);
    let sums = sums(&frames);
    assert_eq!(sums.frames, 9_000);
    assert_eq!(sums.crc, crc(&bytes(&frames)));
    // Each sample that is zero is left out, not each frame.
    let samples = frames.iter().flatten().filter(|sample| **sample != 0);
    let data: Vec<u8> = samples.flat_map(|sample| sample.to_le_bytes()).collect();
    assert_eq!(sums.crc_without_nulls, crc(&data));
    assert_eq!(sums.bytes_without_nulls, data.len() as u64);
}

#[test]
fn accuraterip_of_a_track_in_each_place() {
    let frames = frames(4, 30_000);
    let sums = sums(&frames);
    assert_eq!(sums.middle, accuraterip(&frames, false, false));
    assert_eq!(sums.first, accuraterip(&frames, true, false));
    assert_eq!(sums.last, accuraterip(&frames, false, true));
    assert_eq!(sums.only, accuraterip(&frames, true, true));
}

#[test]
fn a_track_shorter_than_what_is_left_out() {
    for len in [0, 1, 2_939, 2_940, 2_941, 4_000, 5_879, 5_881] {
        let frames = frames(5, len);
        let sums = sums(&frames);
        assert_eq!(sums.first, accuraterip(&frames, true, false), "{len}");
        assert_eq!(sums.last, accuraterip(&frames, false, true), "{len}");
        assert_eq!(sums.only, accuraterip(&frames, true, true), "{len}");
    }
}
