use fi_model::{Checksum, DecodeFault, Integrity, assess};

#[test]
fn a_match_without_faults_is_intact() {
    assert_eq!(assess(&Checksum::Match, &[]), Integrity::Intact);
}

#[test]
fn a_mismatch_is_damaged() {
    assert_eq!(assess(&Checksum::Mismatch, &[]), Integrity::Damaged);
}

#[test]
fn any_fault_is_damaged_whatever_the_checksum() {
    let fault = [DecodeFault::CorruptPacket { at: 10 }];
    for checksum in [Checksum::Match, Checksum::Mismatch, Checksum::Absent] {
        assert_eq!(assess(&checksum, &fault), Integrity::Damaged);
    }
}

#[test]
fn no_checksum_and_no_fault_cannot_be_verified() {
    assert_eq!(assess(&Checksum::Absent, &[]), Integrity::CannotBeVerified);
}
