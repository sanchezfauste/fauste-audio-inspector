use fi_model::{
    BandHoles, Codec, CodecFamily, Cutoff, EffectiveBits, FrameRange, Framing, Headline, Integrity,
    Level, LossyEvidence, RateWall, Reason, Share, Trust, headline, lossy_origin, upsampled,
};
use proptest::prelude::*;

const TRUSTED: Trust = Trust {
    cutoff: true,
    framing: true,
    holes: true,
    upsampling: true,
};

fn share(parts: u32) -> Share {
    Share { parts, of: 12 }
}

fn ranges() -> Vec<FrameRange> {
    vec![FrameRange { start: 0, end: 100 }]
}

fn cutoff() -> Option<Cutoff> {
    Some(Cutoff {
        hz: 16_000,
        drop_db: 50.0,
        share: share(12),
        ranges: ranges(),
    })
}

fn framing(parts: u32) -> Option<Framing> {
    Some(Framing {
        family: CodecFamily::Mp3,
        score: 30.0,
        share: share(parts),
        ranges: ranges(),
    })
}

fn holes() -> Option<BandHoles> {
    Some(BandHoles {
        from_hz: 14_000,
        share: share(10),
        ranges: ranges(),
    })
}

fn wall(empty_above: bool, parts: u32) -> RateWall {
    RateWall {
        source_rate: 44_100,
        empty_above,
        share: share(parts),
        ranges: ranges(),
    }
}

fn evidence(
    cutoff: Option<Cutoff>,
    framing: Option<Framing>,
    holes: Option<BandHoles>,
) -> LossyEvidence {
    LossyEvidence {
        cutoff,
        framing,
        holes,
    }
}

#[test]
fn v1_a_cutoff_alone_is_at_most_suspicious() {
    let level = lossy_origin(&evidence(cutoff(), None, None), &TRUSTED);
    assert_eq!(level, Level::Suspicious);
    let level = lossy_origin(&evidence(cutoff(), None, holes()), &TRUSTED);
    assert_eq!(level, Level::Suspicious);
}

#[test]
fn v2_framing_and_other_evidence_are_almost_certain() {
    for other in [
        evidence(cutoff(), framing(12), None),
        evidence(None, framing(12), holes()),
        evidence(cutoff(), framing(6), holes()),
    ] {
        assert_eq!(lossy_origin(&other, &TRUSTED), Level::AlmostCertain);
    }
}

#[test]
fn v2_framing_in_few_parts_is_not_almost_certain() {
    // Fewer than half of the parts, then fewer than four.
    let few = evidence(cutoff(), framing(5), None);
    assert_eq!(lossy_origin(&few, &TRUSTED), Level::Suspicious);
    let mut short = evidence(cutoff(), framing(3), None);
    if let Some(framing) = &mut short.framing {
        framing.share.of = 3;
    }
    assert_eq!(lossy_origin(&short, &TRUSTED), Level::Suspicious);
}

#[test]
fn v3_framing_alone_is_suspicious() {
    let level = lossy_origin(&evidence(None, framing(12), None), &TRUSTED);
    assert_eq!(level, Level::Suspicious);
}

#[test]
fn v4_a_wall_with_an_empty_band_is_almost_certain() {
    assert_eq!(
        upsampled(Some(&wall(true, 12)), &TRUSTED, &Codec::Flac),
        Level::AlmostCertain
    );
}

#[test]
fn v_dsd_from_pcm_is_never_more_than_suspicious() {
    let dsd = Codec::Dsd { rate: 2_822_400 };
    let level = upsampled(Some(&wall(true, 12)), &TRUSTED, &dsd);
    assert_eq!(level, Level::Suspicious);
}

#[test]
fn v4_a_wall_alone_is_suspicious() {
    assert_eq!(
        upsampled(Some(&wall(false, 12)), &TRUSTED, &Codec::Flac),
        Level::Suspicious
    );
    // Not in every part.
    assert_eq!(
        upsampled(Some(&wall(true, 11)), &TRUSTED, &Codec::Flac),
        Level::Suspicious
    );
    assert_eq!(
        upsampled(None, &TRUSTED, &Codec::Flac),
        Level::NoIndications
    );
}

#[test]
fn v5_integrity_does_not_change_authenticity() {
    // The rules do not even take it: only the headline sees both.
    let lossy = lossy_origin(&evidence(None, None, None), &TRUSTED);
    assert_eq!(lossy, Level::NoIndications);
    let damaged = headline(Integrity::Damaged, lossy, lossy, None);
    assert_eq!(damaged, Headline::Damaged);
}

#[test]
fn v9_an_uncalibrated_detector_never_makes_it_almost_certain() {
    let all = evidence(cutoff(), framing(12), holes());
    let untrusted = |change: fn(&mut Trust)| {
        let mut trust = TRUSTED;
        change(&mut trust);
        trust
    };
    let no_framing = untrusted(|t| t.framing = false);
    assert_eq!(lossy_origin(&all, &no_framing), Level::Suspicious);
    let only_framing = untrusted(|t| (t.cutoff, t.holes) = (false, false));
    assert_eq!(lossy_origin(&all, &only_framing), Level::Suspicious);
    let no_holes = untrusted(|t| t.holes = false);
    assert_eq!(lossy_origin(&all, &no_holes), Level::AlmostCertain);
    let no_upsampling = untrusted(|t| t.upsampling = false);
    let level = upsampled(Some(&wall(true, 12)), &no_upsampling, &Codec::Flac);
    assert_eq!(level, Level::Suspicious);
}

const CLEAR: Level = Level::NoIndications;
const UNKNOWN: Level = Level::NotAssessed(Reason::TooQuiet);

#[test]
fn v11_the_headline_is_the_most_serious_result() {
    let show = |lossy, upsampled| headline(Integrity::Intact, lossy, upsampled, None);
    assert_eq!(show(CLEAR, CLEAR), Headline::NoIndications);
    assert_eq!(show(UNKNOWN, CLEAR), Headline::NotAssessed);
    assert_eq!(show(UNKNOWN, Level::Suspicious), Headline::Suspicious);
    assert_eq!(
        show(Level::Suspicious, Level::AlmostCertain),
        Headline::AlmostCertain
    );
    let damaged = headline(Integrity::Damaged, Level::AlmostCertain, CLEAR, None);
    assert_eq!(damaged, Headline::Damaged);
}

#[test]
fn v11_a_check_that_does_not_apply_is_not_a_gap() {
    let cd = Level::NotAssessed(Reason::RateTooLow);
    assert_eq!(
        headline(Integrity::Intact, CLEAR, cd, None),
        Headline::NoIndications
    );
}

#[test]
fn v11_unused_bits_are_suspicious() {
    let bits = |used| Some(EffectiveBits { used, stated: 24 });
    let show = |bits| headline(Integrity::Intact, CLEAR, CLEAR, bits);
    assert_eq!(show(bits(16)), Headline::Suspicious);
    assert_eq!(show(bits(24)), Headline::NoIndications);
}

#[test]
fn v11_cannot_be_verified_is_never_the_headline() {
    let level = headline(Integrity::CannotBeVerified, CLEAR, CLEAR, None);
    assert_eq!(level, Headline::NoIndications);
}

fn rank(level: Level) -> u8 {
    match level {
        Level::NotAssessed(_) => 0,
        Level::NoIndications => 1,
        Level::Suspicious => 2,
        Level::AlmostCertain => 3,
    }
}

proptest! {
    #[test]
    fn adding_evidence_never_lowers_the_level(
        first in any::<[bool; 3]>(), added in any::<[bool; 3]>(), parts in 1u32..=12,
        trust in any::<[bool; 4]>(),
    ) {
        let trust = Trust { cutoff: trust[0], framing: trust[1], holes: trust[2], upsampling: trust[3] };
        let build = |on: [bool; 3]| evidence(
            cutoff().filter(|_| on[0]), framing(parts).filter(|_| on[1]), holes().filter(|_| on[2]),
        );
        let more = std::array::from_fn(|i| first[i] || added[i]);
        prop_assert!(rank(lossy_origin(&build(more), &trust)) >= rank(lossy_origin(&build(first), &trust)));
    }

    #[test]
    fn without_framing_it_is_never_almost_certain(cut in any::<bool>(), hole in any::<bool>()) {
        let evidence = evidence(cutoff().filter(|_| cut), None, holes().filter(|_| hole));
        prop_assert_ne!(lossy_origin(&evidence, &TRUSTED), Level::AlmostCertain);
    }
}
