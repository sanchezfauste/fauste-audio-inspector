//! Saves the picture of a track without a window:
//! `picture <language> <audio file> <file to write>`.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use fi_analysis::{analyze, spectrogram};
use fi_app::export::Layout;
use fi_app::settings::Settings;
use fi_text::Texts;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [language, audio, out] = args.as_slice() else {
        return Err("picture <language> <audio file> <file to write>".into());
    };
    let (audio, go) = (Path::new(audio), AtomicBool::new(false));
    let report = analyze(audio, &go)?.ok_or("cancelled")?;
    let source = spectrogram(audio, None, &go)?.ok_or("cancelled")?;
    let name = audio.file_name().unwrap_or_default().to_string_lossy();
    let levels = Settings::default().range_db;
    let layout = Layout::new(
        &Texts::new(language),
        &name,
        &report,
        false,
        &source,
        levels,
    );
    std::fs::write(out, layout.paint(&source, levels).png()?)?;
    Ok(())
}
