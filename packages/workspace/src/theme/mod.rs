//! Visual language for Splic Desktop: palette, typography and motion.
//!
//! Colours and radii mirror `packages/site/app/globals.css` (`@theme`) so the
//! desktop app and the website read as one product. The sign-in card adds a
//! single signature detail from the reference design: a thin coral hairline
//! border on a near-black surface.

mod assets;
mod fonts;

pub(crate) use assets::BrandAssets;

use egui::{Color32, FontFamily, FontId, Rgba, Stroke};

// ── Splic Professional Monochrome Design System ────────────────────────────

/// Main application workspace background (#0B0B0B).
pub(crate) const BG_MAIN: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0B);
/// Sidebar & status bar background (#101010).
pub(crate) const BG_SIDEBAR: Color32 = Color32::from_rgb(0x10, 0x10, 0x10);
/// Elevated surface for cards and panels (#141414).
pub(crate) const SURFACE_ELEVATED: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
/// Secondary surface for hover and selected states (#191919).
pub(crate) const SURFACE_SECONDARY: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
/// Primary border for cards and panels (#252525).
pub(crate) const BORDER_PRIMARY: Color32 = Color32::from_rgb(0x25, 0x25, 0x25);
/// Secondary border for internal dividers (#1D1D1D).
pub(crate) const BORDER_SECONDARY: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x1D);
/// Primary text for headings and important text (#F2F2F2).
pub(crate) const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
/// Secondary text for descriptions (#A0A0A0).
pub(crate) const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xA0, 0xA0, 0xA0);
/// Muted text for timestamps and metadata (#707070).
pub(crate) const TEXT_MUTED: Color32 = Color32::from_rgb(0x70, 0x70, 0x70);
/// Primary button background (#F2F2F2).
pub(crate) const BTN_PRIMARY: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
/// Primary button text (#101010).
pub(crate) const BTN_PRIMARY_TEXT: Color32 = Color32::from_rgb(0x10, 0x10, 0x10);
/// Operational green status for Synced and Agent Ready (#34D399).
pub(crate) const STATUS_GREEN: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99);
/// Amber status dot for plugin update-available (#E0B25A).
pub(crate) const STATUS_AMBER: Color32 = Color32::from_rgb(0xE0, 0xB2, 0x5A);

// ── Backward-compat aliases ────────────────────────────────────────────────
pub(crate) const MIDNIGHT: Color32 = BG_MAIN;
pub(crate) const MIDNIGHT_RAISED: Color32 = BG_SIDEBAR;
pub(crate) const SURFACE: Color32 = SURFACE_ELEVATED;
pub(crate) const SURFACE_HOVER: Color32 = SURFACE_SECONDARY;
pub(crate) const SURFACE_SELECTED: Color32 = SURFACE_SECONDARY;
pub(crate) const SURFACE_RAISED: Color32 = SURFACE_SECONDARY;

pub(crate) const ACCENT: Color32 = BTN_PRIMARY;
pub(crate) const ACCENT_HOVER: Color32 = Color32::from_rgb(0xE5, 0xE5, 0xE5);
pub(crate) const ACCENT_DIM: Color32 = Color32::from_rgba_premultiplied(30, 30, 30, 40);

pub(crate) const BORDER_SUBTLE: Color32 = BORDER_PRIMARY;
pub(crate) const BORDER_INTERACTIVE: Color32 = Color32::from_rgb(0x35, 0x35, 0x35);
pub(crate) const BORDER_DEFAULT: Color32 = BORDER_PRIMARY;

pub(crate) const TEXT_TERTIARY: Color32 = TEXT_MUTED;
pub(crate) const TEXT_ON_ACCENT: Color32 = BTN_PRIMARY_TEXT;
pub(crate) const TEXT_INVERSE: Color32 = BTN_PRIMARY_TEXT;
pub(crate) const WARM_WHITE: Color32 = TEXT_PRIMARY;
pub(crate) const MUTED_SILVER: Color32 = TEXT_SECONDARY;
pub(crate) const DIM_GREY: Color32 = TEXT_MUTED;
pub(crate) const OBSIDIAN_BLACK: Color32 = BG_MAIN;
pub(crate) const DEEP_GRAPHITE: Color32 = BG_SIDEBAR;
pub(crate) const ELEVATED_GRAPHITE: Color32 = SURFACE_ELEVATED;
pub(crate) const RAISED_SURFACE: Color32 = SURFACE_SECONDARY;
pub(crate) const SUBTLE_BORDER: Color32 = BORDER_PRIMARY;
pub(crate) const BG: Color32 = BG_MAIN;

// Muted monochrome gradient tokens for thumbnails
pub(crate) const FILMCRAFT_GRAD_A: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
pub(crate) const FILMCRAFT_GRAD_B: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
pub(crate) const EFFECTCRAFT_GRAD_A: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
pub(crate) const EFFECTCRAFT_GRAD_B: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
pub(crate) const LIGHTCRAFT_GRAD_A: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
pub(crate) const LIGHTCRAFT_GRAD_B: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);

// Coral used only in Auth card hairline
pub(crate) const CORAL: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x8A);
pub(crate) const SUCCESS: Color32 = STATUS_GREEN;
pub(crate) const WARNING: Color32 = Color32::from_rgb(0xE7, 0xBC, 0x78);
pub(crate) const CORAL_BORDER: Color32 =
    Color32::from_rgba_premultiplied(149, 86, 86, 158);

pub(crate) const GLASS: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 140);
pub(crate) const GLASS_BORDER: Color32 =
    Color32::from_rgba_premultiplied(36, 36, 36, 36);
pub(crate) const LIGHT: Color32 = BTN_PRIMARY;
pub(crate) const LIGHT_HOVER: Color32 = ACCENT_HOVER;
pub(crate) const GLASS_DISABLED: Color32 =
    Color32::from_rgba_premultiplied(15, 15, 15, 154);
pub(crate) const TEXT_DISABLED: Color32 = TEXT_MUTED;

// ── motion (site: 100/150/220/350ms) ────────────────────────────────────────
pub(crate) const MOTION_FAST: f32 = 0.15;
#[allow(dead_code)]
pub(crate) const MOTION_NORMAL: f32 = 0.22;
#[allow(dead_code)]
pub(crate) const MOTION_SLOW: f32 = 0.35;

// ── typography ──────────────────────────────────────────────────────────────

/// Font weight of the bundled Inter faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Weight {
    Regular,
    Medium,
    SemiBold,
}

impl Weight {
    /// The egui font family registered for this weight.
    fn family(self) -> FontFamily {
        match self {
            Self::Regular => FontFamily::Name(fonts::FAMILY_REGULAR.into()),
            Self::Medium => FontFamily::Name(fonts::FAMILY_MEDIUM.into()),
            Self::SemiBold => FontFamily::Name(fonts::FAMILY_SEMIBOLD.into()),
        }
    }
}

/// A [`FontId`] for the given weight and pixel size.
pub(crate) fn font(weight: Weight, size: f32) -> FontId {
    FontId::new(size, weight.family())
}

/// Blend two colours; `t` is clamped to `0..=1`.
///
/// Done in [`Rgba`] so the u8 rounding lives in `ecolor` instead of open-coded
/// float→integer casts here.
pub(crate) fn lerp_color(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let (a, b) = (Rgba::from(from), Rgba::from(to));
    Color32::from(Rgba::from_rgba_premultiplied(
        a.r() + (b.r() - a.r()) * t,
        a.g() + (b.g() - a.g()) * t,
        a.b() + (b.b() - a.b()) * t,
        a.a() + (b.a() - a.a()) * t,
    ))
}

/// `color` with its alpha scaled by `factor` (0 keeps the hue, 1 is opaque).
pub(crate) fn fade(color: Color32, factor: f32) -> Color32 {
    let factor = factor.clamp(0.0, 1.0);
    let rgba = Rgba::from(color);
    Color32::from(Rgba::from_rgba_premultiplied(
        rgba.r() * factor,
        rgba.g() * factor,
        rgba.b() * factor,
        rgba.a() * factor,
    ))
}

/// Ease a float towards `target` over `seconds` — the single source of all
/// hover/entrance transitions so the whole UI moves at the same pace.
///
/// egui requests the follow-up repaints itself while the value is moving.
pub(crate) fn animate(ctx: &egui::Context, id: egui::Id, target: f32, seconds: f32) -> f32 {
    ctx.animate_value_with_time(id, target, seconds)
}

/// Install fonts, visuals and spacing. Called once before the first frame.
pub(crate) fn install(ctx: &egui::Context) {
    fonts::install(ctx);

    // The app is dark-only: pin the theme so the system preference cannot
    // swap the palette out from under the sign-in card.
    ctx.set_theme(egui::Theme::Dark);

    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.visuals = visuals();
    style.animation_time = MOTION_FAST;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.window_margin = egui::Margin::symmetric(16, 12);
    style.spacing.extra_text_line_spacing = 1.0;
    style.text_styles = fonts::text_styles();
    ctx.set_style_of(egui::Theme::Dark, style);
}

fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.override_text_color = Some(TEXT_PRIMARY);
    v.panel_fill = BG_MAIN;
    v.window_fill = SURFACE_ELEVATED;
    v.window_stroke = Stroke::new(1.0, BORDER_PRIMARY);
    v.window_corner_radius = egui::CornerRadius::same(8);
    v.menu_corner_radius = egui::CornerRadius::same(6);
    v.hyperlink_color = TEXT_PRIMARY;
    v.faint_bg_color = SURFACE_SECONDARY;
    v.extreme_bg_color = BG_MAIN;
    v.code_bg_color = SURFACE_SECONDARY;
    v.warn_fg_color = WARNING;
    v.error_fg_color = CORAL;
    v.button_frame = true;
    v.selection.bg_fill = SURFACE_SECONDARY;
    v.selection.stroke = Stroke::new(1.0, Color32::from_rgb(0x40, 0x40, 0x40));

    let stroke = |color: Color32, width: f32| Stroke::new(width, color);
    v.widgets.noninteractive.bg_fill = SURFACE_ELEVATED;
    v.widgets.noninteractive.bg_stroke = stroke(BORDER_PRIMARY, 1.0);
    v.widgets.noninteractive.fg_stroke = stroke(TEXT_SECONDARY, 1.0);
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(6);

    v.widgets.inactive.bg_fill = SURFACE_SECONDARY;
    v.widgets.inactive.weak_bg_fill = SURFACE_SECONDARY;
    v.widgets.inactive.bg_stroke = stroke(BORDER_PRIMARY, 1.0);
    v.widgets.inactive.fg_stroke = stroke(TEXT_PRIMARY, 1.0);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(6);

    v.widgets.hovered.bg_fill = SURFACE_SECONDARY;
    v.widgets.hovered.weak_bg_fill = SURFACE_SECONDARY;
    v.widgets.hovered.bg_stroke = stroke(BORDER_INTERACTIVE, 1.0);
    v.widgets.hovered.fg_stroke = stroke(TEXT_PRIMARY, 1.0);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(6);

    v.widgets.active.bg_fill = SURFACE_SECONDARY;
    v.widgets.active.weak_bg_fill = SURFACE_SECONDARY;
    v.widgets.active.bg_stroke = stroke(BORDER_INTERACTIVE, 1.0);
    v.widgets.active.fg_stroke = stroke(TEXT_PRIMARY, 1.0);
    v.widgets.active.corner_radius = egui::CornerRadius::same(6);

    v.widgets.open.bg_fill = SURFACE_SECONDARY;
    v.widgets.open.weak_bg_fill = SURFACE_SECONDARY;
    v.widgets.open.bg_stroke = stroke(BORDER_PRIMARY, 1.0);
    v.widgets.open.fg_stroke = stroke(TEXT_PRIMARY, 1.0);
    v.widgets.open.corner_radius = egui::CornerRadius::same(6);

    v
}
