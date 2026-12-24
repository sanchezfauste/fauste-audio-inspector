//! Domain types and pure rules: what was measured and what it means.
//! No I/O, no threads.

mod calibration;
mod damage;
mod evidence;
mod integrity;
mod mastering;
mod rip;
mod stream;
mod verdict;

pub use calibration::{CALIBRATION, Calibration};
pub use damage::{Damage, Finding, Marks, is_cut_at_end};
pub use evidence::{
    BandHoles, CodecFamily, Cutoff, EffectiveBits, Framing, LossyEvidence, RateWall, Share,
};
pub use integrity::{Checksum, DecodeFault, Integrity, assess};
pub use mastering::{Band, Dynamics, Loudness, Mastering, Peak, Remark};
pub use rip::{
    ArEntry, ArSum, ArVersion, Comparison, PaperTrack, RipVerdict, TrackSums, compare_tracks,
};
pub use stream::{Codec, FrameRange, SampleFormat, StreamInfo};
pub use verdict::{Headline, Level, Reason, Trust, headline, lossy_origin, upsampled};
