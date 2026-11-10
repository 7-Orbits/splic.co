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

// ── Splic Midnight Design System ───────────────────────────────────────────

// Background layers (deep midnight, blue-shifted)
/// Main application background.
pub(crate) const MIDNIGHT: Color32 = Color32::from_rgb(0x0B, 0x0D, 0x14);
/// Slight lift — sidebar bg.
pub(crate) const MIDNIGHT_RAISED: Color32 = Color32::from_rgb(0x0F, 0x11, 0x18);
/// Card / panel surface.
pub(crate) const SURFACE: Color32 = Color32::from_rgb(0x14, 0x17, 0x20);
/// Hover state surface.
pub(crate) const SURFACE_HOVER: Color32 = Color32::from_rgb(0x1A, 0x1F, 0x2E);
/// Selected item background.
pub(crate) const SURFACE_SELECTED: Color32 = Color32::from_rgb(0x1C, 0x22, 0x35);

// Accent (muted electric indigo/blue)
/// Primary accent — buttons, active nav, selection indicators.
pub(crate) const ACCENT: Color32 = Color32::from_rgb(0x5B, 0x7F, 0xFF);
/// Accent on hover.
pub(crate) const ACCENT_HOVER: Color32 = Color32::from_rgb(0x6B, 0x8F, 0xFF);
/// Tinted background for accent areas (10% alpha of ACCENT).
pub(crate) const ACCENT_DIM: Color32 = Color32::from_rgba_premultiplied(9, 13, 26, 26);

// Borders
/// Card borders, dividers.
pub(crate) const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x1E, 0x24, 0x35);
/// Interactive element borders on hover.
pub(crate) const BORDER_INTERACTIVE: Color32 = Color32::from_rgb(0x35, 0x40, 0x5A);

// Text
/// Headings, primary content (cool near-white).
pub(crate) const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xE8, 0xEA, 0xF2);
/// Supporting text (muted blue-grey).
pub(crate) const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x8B, 0x92, 0xAA);
/// Timestamps, tertiary info.
pub(crate) const TEXT_TERTIARY: Color32 = Color32::from_rgb(0x56, 0x5D, 0x78);
/// Text on accent-coloured backgrounds.
pub(crate) const TEXT_ON_ACCENT: Color32 = Color32::WHITE;

// Editor-specific thumbnail palette
pub(crate) const FILMCRAFT_GRAD_A: Color32 = Color32::from_rgb(0x0E, 0x1A, 0x2A);
pub(crate) const FILMCRAFT_GRAD_B: Color32 = Color32::from_rgb(0x07, 0x10, 0x18);
pub(crate) const EFFECTCRAFT_GRAD_A: Color32 = Color32::from_rgb(0x14, 0x0E, 0x24);
pub(crate) const EFFECTCRAFT_GRAD_B: Color32 = Color32::from_rgb(0x0A, 0x07, 0x14);
pub(crate) const LIGHTCRAFT_GRAD_A: Color32 = Color32::from_rgb(0x0A, 0x1E, 0x18);
pub(crate) const LIGHTCRAFT_GRAD_B: Color32 = Color32::from_rgb(0x05, 0x12, 0x10);

// ── Backward-compat aliases (used by auth_screen.rs and other files we don't modify) ──
pub(crate) const OBSIDIAN_BLACK: Color32 = MIDNIGHT;
pub(crate) const DEEP_GRAPHITE: Color32 = MIDNIGHT_RAISED;
pub(crate) const ELEVATED_GRAPHITE: Color32 = SURFACE;
pub(crate) const RAISED_SURFACE: Color32 = SURFACE_HOVER;
pub(crate) const SUBTLE_BORDER: Color32 = BORDER_SUBTLE;
pub(crate) const WARM_WHITE: Color32 = TEXT_PRIMARY;
pub(crate) const MUTED_SILVER: Color32 = TEXT_SECONDARY;
pub(crate) const DIM_GREY: Color32 = TEXT_TERTIARY;

// ── surfaces (aliases for compat) ───────────────────────────────────────────
/// Page background (`surface.base`).
pub(crate) const BG: Color32 = MIDNIGHT;
/// Raised surface: rows, chips, wells (`surface.raised`).
pub(crate) const SURFACE_RAISED: Color32 = SURFACE_HOVER;
/// Elevated surface: popovers (`surface.elevated`).
pub(crate) const SURFACE_ELEVATED: Color32 = SURFACE_HOVER;

// ── text (additional compat alias) ──────────────────────────────────────────
/// Dark label printed on light buttons (`text.inverse`).
pub(crate) const TEXT_INVERSE: Color32 = Color32::from_rgb(0x11, 0x13, 0x18);

// ── accents ─────────────────────────────────────────────────────────────────
/// Coral/pink signature of the sign-in card; also the error colour.
pub(crate) const CORAL: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x8A);
#[allow(dead_code)]
pub(crate) const SUCCESS: Color32 = Color32::from_rgb(0x80, 0xC9, 0xA0);
pub(crate) const WARNING: Color32 = Color32::from_rgb(0xE7, 0xBC, 0x78);

// ── borders (additional compat aliases) ─────────────────────────────────────
pub(crate) const BORDER_DEFAULT: Color32 = BORDER_SUBTLE;
/// The coral hairline around the sign-in card (CORAL at 62% coverage).
#[allow(dead_code)]
pub(crate) const CORAL_BORDER: Color32 =
    Color32::from_rgba_premultiplied(149, 86, 86, 158);

// ── controls (site `.btn-auth` / `.btn-primary`) ────────────────────────────
/// Translucent black glass used by the provider button at rest.
#[allow(dead_code)]
pub(crate) const GLASS: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 140);
/// 1px white border at 14% over black.
#[allow(dead_code)]
pub(crate) const GLASS_BORDER: Color32 =
    Color32::from_rgba_premultiplied(36, 36, 36, 36);
/// Off-white surface for primary buttons.
pub(crate) const LIGHT: Color32 = WARM_WHITE;
pub(crate) const LIGHT_HOVER: Color32 = Color32::from_rgb(0xE4, 0xE4, 0xDF);
/// Disabled glass surface / label.
#[allow(dead_code)]
pub(crate) const GLASS_DISABLED: Color32 =
    Color32::from_rgba_premultiplied(15, 15, 15, 154);
#[allow(dead_code)]
pub(crate) const TEXT_DISABLED: Color32 = Color32::from_rgb(0x9A, 0x9A, 0x9A);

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
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    v.window_corner_radius = egui::CornerRadius::same(12);
    v.menu_corner_radius = egui::CornerRadius::same(8);
    v.hyperlink_color = ACCENT;
    v.faint_bg_color = SURFACE_HOVER;
    v.extreme_bg_color = Color32::from_rgb(0x05, 0x06, 0x07);
    v.code_bg_color = SURFACE_HOVER;
    v.warn_fg_color = WARNING;
    v.error_fg_color = CORAL;
    v.button_frame = true;
    v.selection.bg_fill = SURFACE_SELECTED;
    v.selection.stroke = Stroke::new(1.0, ACCENT);

    let stroke = |color: Color32, width: f32| Stroke::new(width, color);
    v.widgets.noninteractive.bg_fill = SURFACE;
    v.widgets.noninteractive.bg_stroke = stroke(BORDER_SUBTLE, 1.0);
    v.widgets.noninteractive.fg_stroke = stroke(TEXT_SECONDARY, 1.0);
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);

    v.widgets.inactive.bg_fill = SURFACE_HOVER;
    v.widgets.inactive.weak_bg_fill = SURFACE_HOVER;
    v.widgets.inactive.bg_stroke = stroke(BORDER_DEFAULT, 1.0);
    v.widgets.inactive.fg_stroke = stroke(TEXT_PRIMARY, 1.0);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(8);

    v.widgets.hovered.bg_fill = SURFACE_HOVER;
    v.widgets.hovered.weak_bg_fill = SURFACE_HOVER;
    v.widgets.hovered.bg_stroke = stroke(BORDER_INTERACTIVE, 1.0);
    v.widgets.hovered.fg_stroke = stroke(TEXT_PRIMARY, 1.0);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(8);

    v.widgets.active.bg_fill = SURFACE_SELECTED;
    v.widgets.active.weak_bg_fill = SURFACE_SELECTED;
    v.widgets.active.bg_stroke = stroke(BORDER_INTERACTIVE, 1.0);
    v.widgets.active.fg_stroke = stroke(TEXT_PRIMARY, 1.0);
    v.widgets.active.corner_radius = egui::CornerRadius::same(8);

    v.widgets.open.bg_fill = SURFACE_HOVER;
    v.widgets.open.weak_bg_fill = SURFACE_HOVER;
    v.widgets.open.bg_stroke = stroke(BORDER_DEFAULT, 1.0);
    v.widgets.open.fg_stroke = stroke(TEXT_PRIMARY, 1.0);
    v.widgets.open.corner_radius = egui::CornerRadius::same(8);

    v
}
