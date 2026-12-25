//! What is seen of a session.

pub mod theme;

mod app;
mod dialogs;
mod graphs;
mod list;
mod listen;
pub(crate) mod look;
mod result;
pub(crate) mod spectrogram;
mod view;

pub use app::{Files, InspectorApp, texts_of};
pub use spectrogram::{Picture, palette};
pub use view::View;
