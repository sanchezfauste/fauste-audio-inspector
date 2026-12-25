//! The Nocturne theme of Fauste Player: dark, square corners, violet accent.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Theme};

pub const BG: Color32 = Color32::from_rgb(0x16, 0x18, 0x26);
pub const SURFACE: Color32 = Color32::from_rgb(0x23, 0x25, 0x32);
pub const TEXT: Color32 = Color32::from_rgb(0xe9, 0xe9, 0xed);
pub const ACCENT: Color32 = Color32::from_rgb(0x91, 0x84, 0xd9);
pub const ACCENT_300: Color32 = Color32::from_rgb(0xc9, 0xc1, 0xff);
pub const ACCENT_400: Color32 = Color32::from_rgb(0xb5, 0xab, 0xfc);
/// The selected row.
pub const ACCENT_900: Color32 = Color32::from_rgb(0x2c, 0x28, 0x4a);

pub const NEUTRAL_100: Color32 = Color32::from_rgb(0xf3, 0xf5, 0xfe);
pub const NEUTRAL_200: Color32 = Color32::from_rgb(0xe4, 0xe7, 0xf5);
pub const NEUTRAL_400: Color32 = Color32::from_rgb(0xb2, 0xb6, 0xca);
pub const NEUTRAL_700: Color32 = Color32::from_rgb(0x59, 0x5d, 0x6c);
pub const NEUTRAL_800: Color32 = Color32::from_rgb(0x3f, 0x42, 0x4d);
pub const NEUTRAL_900: Color32 = Color32::from_rgb(0x29, 0x2b, 0x31);

/// What was found, always next to an icon and words.
pub const GOOD: Color32 = Color32::from_rgb(0x3f, 0xc1, 0x68);
pub const DOUBT: Color32 = Color32::from_rgb(0xf0, 0xb1, 0x35);
pub const BAD: Color32 = Color32::from_rgb(0xff, 0x64, 0x5f);

/// Font family names registered by [`fonts`].
pub const MEDIUM: &str = "inter-500";
pub const SEMIBOLD: &str = "inter-600";
pub const ICONS_FILL: &str = "phosphor-fill";

pub const INTER_400: &[u8] = include_bytes!("../../assets/fonts/Inter-400.ttf");
pub const INTER_600: &[u8] = include_bytes!("../../assets/fonts/Inter-600.ttf");

/// Inter for text (three weights) and Phosphor icons (regular mixed into
/// ordinary text, fill as its own family).
pub fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let inter = [
        ("inter-400", INTER_400),
        (MEDIUM, include_bytes!("../../assets/fonts/Inter-500.ttf")),
        (SEMIBOLD, INTER_600),
    ];
    for (name, bytes) in inter {
        fonts
            .font_data
            .insert(name.to_owned(), FontData::from_static(bytes).into());
    }
    let fallbacks = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "inter-400".to_owned());
    for weight in [MEDIUM, SEMIBOLD] {
        let mut keys = vec![weight.to_owned()];
        keys.extend(fallbacks.iter().cloned());
        fonts.families.insert(FontFamily::Name(weight.into()), keys);
    }
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    // Icons in the weight families too, so a bold label can carry one.
    for weight in [MEDIUM, SEMIBOLD] {
        if let Some(keys) = fonts.families.get_mut(&FontFamily::Name(weight.into())) {
            keys.insert(1, "phosphor".to_owned());
        }
    }
    egui_phosphor::add_font_bytes_as_family(
        &mut fonts,
        ICONS_FILL,
        egui_phosphor::Variant::Fill.font_bytes(),
    );
    fonts
}

/// Installs the fonts and the dark visuals: square corners, Nocturne colours.
pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(Theme::Dark);
    ctx.style_mut_of(Theme::Dark, |style| {
        let v = &mut style.visuals;
        v.dark_mode = true;
        v.panel_fill = BG;
        v.window_fill = SURFACE;
        v.extreme_bg_color = BG;
        v.faint_bg_color = SURFACE;
        v.override_text_color = Some(TEXT);
        v.hyperlink_color = ACCENT_400;
        v.selection.bg_fill = ACCENT.gamma_multiply(0.45);
        v.selection.stroke = Stroke::new(1.0, ACCENT_400);
        v.window_corner_radius = CornerRadius::ZERO;
        v.menu_corner_radius = CornerRadius::ZERO;
        v.window_stroke = Stroke::new(1.0, NEUTRAL_800);
        let widgets = &mut v.widgets;
        for w in [
            &mut widgets.noninteractive,
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            w.corner_radius = CornerRadius::ZERO;
        }
        widgets.noninteractive.bg_fill = SURFACE;
        widgets.noninteractive.bg_stroke = Stroke::new(1.0, NEUTRAL_900);
        widgets.noninteractive.fg_stroke = Stroke::new(1.0, NEUTRAL_400);
        widgets.inactive.bg_fill = NEUTRAL_900;
        widgets.inactive.weak_bg_fill = NEUTRAL_900;
        widgets.inactive.fg_stroke = Stroke::new(1.0, NEUTRAL_200);
        widgets.hovered.bg_fill = NEUTRAL_800;
        widgets.hovered.weak_bg_fill = NEUTRAL_800;
        widgets.hovered.bg_stroke = Stroke::new(1.0, NEUTRAL_700);
        widgets.hovered.fg_stroke = Stroke::new(1.0, NEUTRAL_100);
        widgets.active.bg_fill = NEUTRAL_700;
        widgets.active.weak_bg_fill = NEUTRAL_700;
        widgets.active.fg_stroke = Stroke::new(1.0, NEUTRAL_100);
        style.spacing.item_spacing = egui::vec2(6.0, 4.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
    });
}
