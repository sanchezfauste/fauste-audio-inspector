//! Fauste Audio Inspector.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use fi_app::settings::Settings;
use fi_app::ui::{Files, InspectorApp, texts_of, theme};
use fi_text::Value;

fn main() -> ExitCode {
    let folder = fi_app::paths::data_dir();
    let _log = folder
        .as_ref()
        .and_then(|folder| fi_app::logging::init(&folder.join("logs")));
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "started");
    let in_folder = |name| folder.as_ref().map(|folder| folder.join(name));
    let files = Files {
        settings: in_folder("settings.toml"),
        list: in_folder("list.bin"),
        cache: fi_app::paths::cache_dir(),
    };
    let settings = files.settings.as_deref().map(Settings::load);
    let (settings, problem) = settings.unwrap_or_default();
    let texts = texts_of(&settings);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Fauste Audio Inspector")
        .with_app_id("com.sanchezfauste.FausteAudioInspector")
        .with_inner_size([1200.0, 800.0])
        .with_min_inner_size([720.0, 480.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        event_loop_builder: Some(Box::new(prefer_x11)),
        // The size and place of the window come back at the next start.
        persistence_path: folder.map(|folder| folder.join("window.ron")),
        ..Default::default()
    };
    // Files given at the start, as when they are dropped on the icon.
    let paths: Vec<_> = std::env::args_os().skip(1).map(Into::into).collect();
    let result = eframe::run_native(
        "fauste-audio-inspector",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            let mut app = InspectorApp::new(&cc.egui_ctx, settings, files)?.with_problem(problem);
            if !paths.is_empty() {
                app.session_mut().add(paths);
            }
            Ok(Box::new(app))
        }),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "could not start");

            let said = texts.get(
                "error-no-window",
                &[("error", Value::Text(error.to_string()))],
            );
            eprintln!("{said}");
            // On Windows there is no console: without this it would seem that
            // nothing happened.
            let _ = rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Fauste Audio Inspector")
                .set_description(said)
                .show();
            ExitCode::FAILURE
        }
    }
}

/// On a Wayland desktop the window goes through XWayland where there is one,
/// as in Fauste Player: winit cannot receive dropped files on Wayland.
#[cfg(target_os = "linux")]
fn prefer_x11(builder: &mut eframe::EventLoopBuilder<eframe::UserEvent>) {
    use winit::platform::x11::EventLoopBuilderExtX11;
    if std::env::var_os("DISPLAY").is_some_and(|display| !display.is_empty()) {
        builder.with_x11();
    }
}

#[cfg(not(target_os = "linux"))]
fn prefer_x11(_: &mut eframe::EventLoopBuilder<eframe::UserEvent>) {}
