//! An album and its papers: the rip logs and checksums found next to its
//! files, compared with its audio. Nothing is ever written, and nothing is
//! asked of the network.

#![deny(clippy::indexing_slicing)]

mod album;
mod paper;

pub use album::{Album, AlbumTrack, Checked, Coherence, Odd, album, is_whole};
pub use paper::{FileHash, FileSum, Paper, PaperError, is_paper, parse, read_paper};
