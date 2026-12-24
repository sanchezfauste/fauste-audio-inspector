use fi_analysis::BitCounter;
use fi_model::EffectiveBits;

fn effective(channels: &[Vec<i32>], stated: u8) -> Option<EffectiveBits> {
    let mut counter = BitCounter::default();
    counter.add(channels);
    counter.effective(stated)
}

#[test]
fn padded_16_bit_audio_uses_16_of_24_bits() {
    let bits = effective(&[vec![0x1235_0000, -0x0001_0000]], 24);
    assert_eq!(
        bits,
        Some(EffectiveBits {
            used: 16,
            stated: 24
        })
    );
}

#[test]
fn one_low_bit_anywhere_counts() {
    let mut counter = BitCounter::default();
    counter.add(&[vec![0x1235_0000; 100]]);
    counter.add(&[vec![0x0000_0100]]);
    assert_eq!(counter.effective(24).unwrap().used, 24);
}

#[test]
fn channels_are_counted_together() {
    let bits = effective(&[vec![0x0010_0000], vec![0x0001_0000]], 24);
    assert_eq!(bits.unwrap().used, 16);
}

#[test]
fn silence_has_no_effective_bits() {
    assert_eq!(effective(&[vec![0; 100]], 24), None);
}
