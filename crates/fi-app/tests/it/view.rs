use fi_app::ui::{View, palette};
use fi_model::FrameRange;

const RATE: u32 = 44_100;

fn whole() -> View {
    let all = FrameRange {
        start: 0,
        end: 8_820_000,
    };
    View::new(all, RATE)
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1.5, "{a} {b}");
}

#[test]
fn zoom_keeps_the_point_under_the_pointer() {
    let mut view = whole();
    for (factor, at) in [(0.5, 0.3), (0.2, 0.9), (0.7, 0.0), (1.3, 0.5)] {
        let (time, hz) = (view.frame_at(at), view.hz_at(at));
        view.zoom_time(factor, at);
        close(view.frame_at(at), time);
        view.zoom_hz(factor, at);
        close(view.hz_at(at), hz);
    }
}

#[test]
fn a_view_never_leaves_the_track() {
    let mut view = whole();
    view.zoom_time(0.1, 0.0);
    view.zoom_hz(0.1, 1.0);
    let span = view.range().end - view.range().start;
    for (x, y) in [(-9.0, 9.0), (50.0, -50.0), (-0.3, 0.2)] {
        view.pan(x, y);
        assert!(view.range().end <= 8_820_000);
        assert_eq!(view.range().end - view.range().start, span);
        assert!(view.hz_at(0.0) >= 0.0 && view.hz_at(1.0) <= 22_050.0);
    }
    view.zoom_time(1e9, 0.5);
    view.zoom_hz(1e9, 0.5);
    assert_eq!(view, whole());
    // Nor is there an end to zooming in that shows nothing.
    view.zoom_time(1e-9, 0.5);
    view.zoom_hz(1e-9, 0.5);
    assert!(view.range().end - view.range().start >= 1024);
    assert!(view.hz_at(1.0) - view.hz_at(0.0) >= 200.0);
    view.reset();
    assert_eq!(view, whole());
}

#[test]
fn a_very_short_track_has_a_view() {
    for end in [0, 1, 500] {
        let mut view = View::new(FrameRange { start: 0, end }, RATE);
        view.zoom_time(0.5, 0.5);
        view.pan(1.0, 1.0);
        assert_eq!(view.range(), FrameRange { start: 0, end });
    }
}

#[test]
fn evidence_is_brought_into_view() {
    let mut view = whole();
    let part = |start, end| FrameRange { start, end };
    view.see(&[part(4_000_000, 4_032_768), part(5_000_000, 5_032_768)]);
    let range = view.range();
    assert!(range.start < 4_000_000 && range.end > 5_032_768);
    assert!(range.end - range.start < 2_000_000, "{range:?}");
    // The frequencies are all in view, to compare with.
    assert_eq!(view.hz_at(1.0), 22_050.0);
}

#[test]
fn the_colour_scale_grows_in_lightness() {
    let lightness = |color: egui::Color32| {
        let linear = |v: u8| (f64::from(v) / 255.0).powf(2.2);
        0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
    };
    let palette = palette();
    assert_eq!(palette.len(), 256);
    for pair in palette.windows(2) {
        assert!(lightness(pair[1]) >= lightness(pair[0]) - 1e-3, "{pair:?}");
    }
    assert!(lightness(palette[0]) < 0.02 && lightness(palette[255]) > 0.7);
}
