//! What the application says about its own reliability (spec §4.3).

/// How genuine recordings came out in calibration: counts from the held-out
/// set, published in `docs/technical/calibration.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Calibration {
    pub genuine_tracks: u32,
    pub genuine_albums: u32,
    /// Genuine tracks reported with a lossy origin that is almost certain.
    pub lossy_almost_certain: u32,
    /// Genuine tracks reported as suspicious of a lossy origin.
    pub lossy_suspicious: u32,
}

/// For version 1 of the thresholds.
pub const CALIBRATION: Calibration = Calibration {
    genuine_tracks: 61,
    genuine_albums: 5,
    lossy_almost_certain: 0,
    lossy_suspicious: 0,
};
