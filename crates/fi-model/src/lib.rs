//! Domain types and pure rules: what was measured and what it means.
//! No I/O, no threads.

mod integrity;
mod stream;

pub use integrity::{Checksum, DecodeFault, Integrity, assess};
pub use stream::{Codec, FrameRange, SampleFormat, StreamInfo};
