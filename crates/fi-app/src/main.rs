//! Fauste Audio Inspector.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use fi_app::ui::{InspectorApp, theme};

fn main() -> ExitCode {
    let language = fi_text::choose(None, sys_locale::get_locale().as_deref());
    let viewport = egui::ViewportBuilder::default()
        .with_title("Fauste Audio Inspector")
        .with_app_id("com.sanchezfauste.FausteAudioInspector")
        .with_inner_size([1200.0, 800.0])
        .with_min_inner_size([720.0, 480.0]);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    // Files given at the start, as when they are dropped on the icon.
    let paths: Vec<_> = std::env::args_os().skip(1).map(Into::into).collect();
    let result = eframe::run_native(
        "fauste-audio-inspector",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            let mut app = InspectorApp::new(&cc.egui_ctx, language)?;
            if !paths.is_empty() {
                app.session_mut().add(paths);
            }
            Ok(Box::new(app))
        }),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
