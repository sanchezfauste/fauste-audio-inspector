//! What is seen of a session.

pub mod theme;

mod app;
mod dialogs;
mod list;
mod look;
mod result;
mod spectrogram;
mod view;

pub use app::InspectorApp;
pub use spectrogram::{Picture, palette};
pub use view::View;
