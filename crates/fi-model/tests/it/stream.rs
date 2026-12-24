use fi_model::{Codec, FrameRange};

#[test]
fn a_range_converts_to_seconds() {
    let range = FrameRange {
        start: 44_100,
        end: 66_150,
    };
    assert_eq!(range.seconds(44_100), Some((1.0, 1.5)));
    assert_eq!(range.seconds(0), None);
}

#[test]
fn codecs_know_whether_they_are_lossless() {
    for codec in [Codec::Flac, Codec::Alac, Codec::Pcm] {
        assert_eq!(codec.is_lossless(), Some(true), "{codec:?}");
    }
    for codec in [Codec::Mp3, Codec::Aac, Codec::Vorbis] {
        assert_eq!(codec.is_lossless(), Some(false), "{codec:?}");
    }
    assert_eq!(Codec::Other("adpcm".into()).is_lossless(), None);
}
