use fi_analysis::{Coverage, Limit, PartCutoff, PartFindings, PartFraming, PartHoles, PartWall};
use fi_analysis::{REPORT_VERSION, Report, THRESHOLDS_VERSION};
use fi_decode::Outcome;
use fi_model::{
    ArSum, Band, BandHoles, Checksum, Codec, CodecFamily, Cutoff, Damage, DecodeFault,
    EffectiveBits, FrameRange, Framing, Headline, Integrity, Level, LossyEvidence, Loudness, Marks,
    Mastering, Peak, RateWall, Reason, SampleFormat, Share, StreamInfo, TrackSums,
};
use md5::{Digest, Md5};

/// With something in every field, and none alike.
fn full() -> Report {
    let share = |parts| Share { parts, of: 40 };
    let range = |start| FrameRange { start, end: 900 };
    let marks = |start| Marks {
        ranges: vec![range(start)],
        total: start as u32,
    };
    let sum = |v1| ArSum { v1, v2: v1 + 50 };
    let peak = |value| Peak { value, at: 77 };
    let part = |reason: Option<Reason>| PartFindings {
        range: range(60),
        framing: reason.map_or(
            Ok(PartFraming {
                family: CodecFamily::Aac,
                score: 9.5,
                alignment: 61,
            }),
            Err,
        ),
        cutoff: reason.map_or(
            Ok(PartCutoff {
                hz: 16_000.0,
                drop_db: 41.0,
            }),
            Err,
        ),
        wall: reason.map_or(
            Ok(PartWall::At {
                source_rate: 44_100,
                above_db: 3.0,
            }),
            Err,
        ),
        holes: reason.is_none().then_some(PartHoles {
            from_hz: 12_000.0,
            rate: 2.0,
        }),
    };
    Report {
        info: StreamInfo {
            codec: Codec::Dsd { rate: 2_822_400 },
            sample_rate: 88_200,
            channels: 2,
            format: Some(SampleFormat::Int { bits: 24 }),
            declared_frames: Some(1000),
        },
        outcome: Outcome {
            checksum: Checksum::Absent,
            faults: vec![
                DecodeFault::Gap(range(1)),
                DecodeFault::CorruptPacket { at: 2 },
            ],
            faults_omitted: 3,
            decoded_frames: 999,
        },
        integrity: Integrity::CannotBeVerified,
        lossy: LossyEvidence {
            cutoff: Some(Cutoff {
                hz: 16_100,
                drop_db: 40.0,
                share: share(4),
                ranges: vec![range(5)],
            }),
            framing: Some(Framing {
                family: CodecFamily::Vorbis,
                score: 8.0,
                share: share(6),
                ranges: vec![range(7)],
            }),
            holes: Some(BandHoles {
                from_hz: 11_000,
                share: share(8),
                ranges: vec![range(9)],
            }),
        },
        lossy_origin: Level::NotAssessed(Reason::Repeating),
        wall: Some(RateWall {
            source_rate: 48_000,
            empty_above: true,
            share: share(10),
            ranges: vec![range(11)],
        }),
        upsampled: Level::Suspicious,
        bits: Some(EffectiveBits {
            used: 16,
            stated: 24,
        }),
        headline: Headline::Damaged,
        limits: vec![Limit::DsdNoise, Limit::DsdSource],
        coverage: Coverage {
            framing: share(12),
            cutoff: share(13),
            holes: share(14),
            upsampling: share(15),
        },
        parts: vec![part(None), part(Some(Reason::RateTooLow))],
        thresholds_version: 16,
        damage: Some(Damage {
            dropouts: marks(17),
            stuck: marks(18),
            clicks: marks(19),
            starts_with_sound: true,
            ends_with_sound: false,
        }),
        sums: Some(TrackSums {
            frames: 20,
            crc: 21,
            crc_without_nulls: 22,
            bytes_without_nulls: 23,
            middle: sum(24),
            first: sum(25),
            last: sum(26),
            only: sum(27),
        }),
        mastering: Mastering {
            loudness: Some(Loudness {
                integrated: -14.0,
                range: Some(5.0),
                loudest: Some(peak(-9.0)),
            }),
            true_peak: Some(peak(0.5)),
            sample_peak_db: Some(-0.5),
            dynamic_range: Some(8.0),
            clipping: marks(28),
            clipped_longest: 29,
            correlation: Some(0.5),
            balance_db: Some(1.0),
            identical: true,
            silent: vec![true, false],
            offset: vec![0.01],
            quietest_db: Some(-70.0),
            spectrum: vec![Band {
                hz: 100.0,
                db: -30.0,
            }],
            curve: vec![Some(-20.0), None],
        },
    }
}

#[test]
fn the_shape_of_a_report_is_that_of_its_version() {
    let bytes = postcard::to_stdvec(&full()).unwrap();
    let back: Report = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(back, full());
    let digest = Md5::digest(&bytes);
    let digest: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(
        (REPORT_VERSION, THRESHOLDS_VERSION, digest.as_str()),
        (1, 1, "9925288465974c697d50970a4456b233"),
        "a report has another shape: raise REPORT_VERSION, and write the new digest here"
    );
}
