//! Small building blocks shared by the screens.

use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, Sense, Stroke, StrokeKind,
    TextureHandle, Ui, Vec2,
};

use crate::auth::{ErrorCopy, Severity};
use crate::theme::{self, BrandAssets, Weight};

/// Radius of the sign-in card.
#[allow(dead_code)]
pub(crate) const CARD_RADIUS: u8 = 14;

/// Radius of controls, matching the site's `.btn-auth`.
pub(crate) const CONTROL_RADIUS: u8 = 8;

/// UV rectangle covering a whole texture.
const FULL_UV: Rect = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));

/// Tight UV rectangle enclosing the official Splic logo mark inside `logo-mark.png`.
pub(crate) const SPLIC_LOGO_UV: Rect = Rect::from_min_max(
    Pos2::new(186.0 / 500.0, 182.0 / 500.0),
    Pos2::new(314.0 / 500.0, 325.0 / 500.0),
);

/// Exact aspect ratio of the Splic logo mark (128 / 143 ≈ 0.8951).
pub(crate) const SPLIC_LOGO_ASPECT: f32 = 128.0 / 143.0;

/// Draw the official Splic logo mark, strictly preserving its aspect ratio.
pub(crate) fn splic_logo_mark(ui: &mut Ui, assets: &BrandAssets, height: f32) -> Rect {
    let width = (height * SPLIC_LOGO_ASPECT).round();
    let size = Vec2::new(width, height);
    let (_id, rect) = ui.allocate_space(size);
    ui.painter().image(assets.logo.id(), rect, SPLIC_LOGO_UV, Color32::WHITE);
    rect
}

/// Draw the official Splic logo mark centered at `center`.
pub(crate) fn splic_logo_mark_at(
    painter: &egui::Painter,
    assets: &BrandAssets,
    center: Pos2,
    height: f32,
) -> Rect {
    let width = (height * SPLIC_LOGO_ASPECT).round();
    let rect = Rect::from_center_size(center, Vec2::new(width, height));
    painter.image(assets.logo.id(), rect, SPLIC_LOGO_UV, Color32::WHITE);
    rect
}

/// Render `add_contents` in a layer that sizes itself to its content and
/// stays centred inside `bounds`.
///
/// An [`egui::Area`] runs an invisible sizing pass on its first frame and
/// then re-centres on every frame after that, so the panel keeps its middle
/// position while its content grows — a status row appearing, a longer error
/// message, a narrower window. The width is pinned by the caller so the text
/// wrapping (and therefore the height) cannot oscillate.
pub(crate) fn centered_layer<R>(
    ui: &Ui,
    id: egui::Id,
    bounds: Rect,
    width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    egui::Area::new(id)
        .constrain_to(bounds)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .layout(Layout::top_down(Align::Center))
        .interactable(false)
        .fade_in(false)
        .show(ui.ctx(), |ui| {
            ui.set_width(width);
            add_contents(ui)
        })
}

/// The near-black card with the coral hairline from the reference design.
#[allow(dead_code)]
pub(crate) fn card(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::NONE
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::CORAL_BORDER))
        .corner_radius(CornerRadius::same(CARD_RADIUS))
        .inner_margin(egui::Margin::symmetric(26, 30))
        .show(ui, add_contents);
}

/// The Splic mark, centred in a box of `size` pixels.
pub(crate) fn logo(ui: &mut Ui, assets: &BrandAssets, size: f32) {
    let width = ui.available_width();
    let (_id, rect) = ui.allocate_space(Vec2::new(width, size));
    let image = Rect::from_center_size(rect.center(), Vec2::splat(size));
    ui.painter()
        .image(assets.logo.id(), image, FULL_UV, Color32::WHITE);
}

/// `texture` drawn in a square of `size` pixels at the cursor.
///
/// Used where a mark sits inline with other content, such as the top bar.
pub(crate) fn icon(ui: &mut Ui, texture: &TextureHandle, size: f32) -> Rect {
    let (_id, rect) = ui.allocate_space(Vec2::splat(size));
    ui.painter()
        .image(texture.id(), rect, FULL_UV, Color32::WHITE);
    rect
}

/// Centred, wrapping headline text.
pub(crate) fn heading(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    let font = theme::font(Weight::SemiBold, size);
    ui.vertical_centered(|ui| {
        ui.add(egui::Label::new(
            egui::RichText::new(text).font(font).color(color),
        ).wrap());
    });
}

/// Centred, wrapping secondary text.
pub(crate) fn body(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    let font = theme::font(Weight::Regular, size);
    ui.vertical_centered(|ui| {
        ui.add(
            egui::Label::new(egui::RichText::new(text).font(font).color(color))
                .wrap(),
        );
    });
}

/// A small pill used for status labels such as `DEV MOCK`.
pub(crate) fn chip(ui: &mut Ui, text: &str, color: Color32) {
    let font = theme::font(Weight::Medium, 10.0);
    let (_id, rect) = ui.allocate_space(Vec2::new(chip_width(ui, text, &font, color), 18.0));
    ui.painter()
        .rect_filled(rect, CornerRadius::same(9), theme::fade(color, 0.12));
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0, theme::fade(color, 0.45)),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font,
        color,
    );
}

/// The "Continue with Google" button from the reference design:
/// wide light off-white button with dark text, centered Google icon, and subtle hover.
pub(crate) fn google_button(
    ui: &mut Ui,
    assets: &BrandAssets,
    label: &str,
    enabled: bool,
) -> egui::Response {
    let id = ui.next_auto_id();
    let width = ui.available_width().min(380.0);
    let size = Vec2::new(width, 48.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);

    let (fill, label_color) = if enabled {
        let hovered = response.hovered();
        let target = if hovered { 1.0 } else { 0.0 };
        let t = theme::animate(ui.ctx(), id.with("google-button"), target, theme::MOTION_FAST);
        (
            theme::lerp_color(
                Color32::from_rgb(244, 243, 240),
                Color32::from_rgb(235, 234, 230),
                t,
            ),
            Color32::from_rgb(17, 17, 17),
        )
    } else {
        (
            Color32::from_rgb(200, 200, 200),
            Color32::from_rgb(100, 100, 100),
        )
    };

    let radius = CornerRadius::same(CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, fill);

    let font = theme::font(Weight::Medium, 15.0);
    let icon_size = 20.0;
    let gap = 12.0;
    let text_width = measure(ui, label, &font, label_color);
    let content_width = icon_size + gap + text_width;
    let left = rect.center().x - content_width * 0.5;
    let icon = Rect::from_center_size(
        Pos2::new(left + icon_size * 0.5, rect.center().y),
        Vec2::splat(icon_size),
    );
    ui.painter()
        .image(assets.google_g.id(), icon, FULL_UV, Color32::WHITE);
    ui.painter().text(
        Pos2::new(left + icon_size + gap, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        label_color,
    );

    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            radius,
            Stroke::new(2.0, Color32::from_rgb(255, 119, 125)),
            StrokeKind::Outside,
        );
    }
    response
}

/// The Splic logo badge: rounded square container with the official Splic logo
/// mark centered inside.
pub(crate) fn splic_logo_badge(ui: &mut Ui, assets: &BrandAssets, size: f32) {
    let width = ui.available_width();
    let (_id, rect) = ui.allocate_space(Vec2::new(width, size));
    let center = rect.center();
    let box_rect = Rect::from_center_size(center, Vec2::splat(size));
    let scale = size / 64.0;

    let painter = ui.painter();
    // Rounded square container (matching the approved design)
    let radius = CornerRadius::same((16.0 * scale).round() as u8);
    painter.rect_filled(box_rect, radius, theme::MIDNIGHT_RAISED);
    painter.rect_stroke(
        box_rect,
        radius,
        Stroke::new(1.0 * scale, theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );

    // Official Splic logo mark (tight UV from packages/workspace/assets/logo-mark.png)
    let logo_h = 32.0 * scale;
    let logo_w = (logo_h * SPLIC_LOGO_ASPECT).round();
    let logo_rect = Rect::from_center_size(center, Vec2::new(logo_w, logo_h));
    painter.image(assets.logo.id(), logo_rect, SPLIC_LOGO_UV, Color32::WHITE);
}

/// Splic Obsidian primary button:
/// Warm White background with dark text, subtle hover highlight, 8px corner radius.
pub(crate) fn obsidian_primary_button(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 14.0);
    let text_width = measure(ui, label, &font, theme::TEXT_INVERSE);
    let size = Vec2::new((text_width + 36.0).max(120.0), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let target = if response.hovered() { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("obsidian-primary"), target, theme::MOTION_FAST);
    let fill = theme::lerp_color(theme::WARM_WHITE, Color32::from_rgb(0xE4, 0xE4, 0xDF), t);

    let radius = CornerRadius::same(CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        Color32::from_rgb(0x11, 0x13, 0x18),
    );

    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            radius,
            Stroke::new(2.0, theme::WARM_WHITE),
            StrokeKind::Outside,
        );
    }
    response
}

/// Splic Obsidian secondary / quiet button:
/// Elevated graphite or transparent fill, subtle border, warm white / muted silver text.
pub(crate) fn obsidian_secondary_button(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 13.0);
    let text_width = measure(ui, label, &font, theme::WARM_WHITE);
    let size = Vec2::new(text_width + 24.0, height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let target = if response.hovered() { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("obsidian-secondary"), target, theme::MOTION_FAST);
    let fill = theme::lerp_color(theme::ELEVATED_GRAPHITE, theme::RAISED_SURFACE, t);
    let stroke_color = theme::lerp_color(theme::SUBTLE_BORDER, Color32::from_rgb(0x3E, 0x44, 0x52), t);
    let text_color = theme::lerp_color(theme::MUTED_SILVER, theme::WARM_WHITE, t);

    let radius = CornerRadius::same(CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().rect_stroke(rect, radius, Stroke::new(1.0, stroke_color), StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        text_color,
    );
    response
}

/// Top navigation bar button with active and hover states.
pub(crate) fn obsidian_nav_button(ui: &mut Ui, label: &str, is_active: bool) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 13.0);
    let text_width = measure(ui, label, &font, theme::WARM_WHITE);
    let size = Vec2::new(text_width + 20.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let hovered = response.hovered();
    let target = if hovered || is_active { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("obsidian-nav"), target, theme::MOTION_FAST);

    let fill = if is_active {
        theme::RAISED_SURFACE
    } else {
        theme::lerp_color(Color32::TRANSPARENT, theme::RAISED_SURFACE, t)
    };
    let text_color = if is_active {
        theme::WARM_WHITE
    } else {
        theme::lerp_color(theme::MUTED_SILVER, theme::WARM_WHITE, t)
    };

    let radius = CornerRadius::same(6);
    ui.painter().rect_filled(rect, radius, fill);
    if is_active {
        ui.painter().rect_stroke(rect, radius, Stroke::new(1.0, theme::SUBTLE_BORDER), StrokeKind::Inside);
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        text_color,
    );
    response
}

/// Subtle dark radial tonal variation across the window background.
pub(crate) fn background_tonal_variation(painter: &egui::Painter, bounds: Rect) {
    let center = Pos2::new(bounds.center().x, bounds.top() + bounds.height() * 0.42);
    let radius_x = bounds.width() * 0.55;
    let radius_y = bounds.height() * 0.55;

    let segments = 32;
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(egui::epaint::Vertex {
        pos: center,
        uv: egui::epaint::WHITE_UV,
        color: Color32::from_rgba_unmultiplied(255, 255, 255, 9),
    });

    for s in 0..segments {
        let angle = (s as f32) / (segments as f32) * std::f32::consts::TAU;
        let pos = Pos2::new(
            center.x + angle.cos() * radius_x,
            center.y + angle.sin() * radius_y,
        );
        mesh.vertices.push(egui::epaint::Vertex {
            pos,
            uv: egui::epaint::WHITE_UV,
            color: Color32::from_rgba_unmultiplied(255, 255, 255, 0),
        });

        let next = if s + 1 == segments { 1 } else { s + 2 };
        mesh.add_triangle(0, (s + 1) as u32, next as u32);
    }

    painter.add(egui::Shape::mesh(mesh));
}

/// Subtle horizontal timeline-like tick pattern near the bottom edge.
pub(crate) fn bottom_timeline_ticks(painter: &egui::Painter, bounds: Rect) {
    let base_y = bounds.bottom() - 21.0;
    let center_x = bounds.center().x;
    let step = 12.0;

    let available_half_w = (bounds.width() - 96.0) * 0.5;
    if available_half_w <= 0.0 {
        return;
    }
    let count = (available_half_w / step).floor() as i32;

    let max_dist = (count as f32) * step;
    let fade_start = (max_dist * 0.48).max(100.0);

    for i in -count..=count {
        let x = center_x + (i as f32) * step;
        let is_tall = i % 6 == 0;
        let height = if is_tall { 28.0 } else { 15.0 };

        let dist = (x - center_x).abs();
        let alpha_factor = if dist <= fade_start {
            1.0
        } else {
            ((max_dist - dist) / (max_dist - fade_start)).clamp(0.0, 1.0)
        };

        let alpha = if is_tall {
            (28.0 * alpha_factor).round() as u8
        } else {
            (17.0 * alpha_factor).round() as u8
        };

        if alpha > 0 {
            painter.line_segment(
                [Pos2::new(x, base_y - height), Pos2::new(x, base_y)],
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, alpha)),
            );
        }
    }
}

/// Terms of Service and Privacy Policy copy with underlined links.
pub(crate) fn terms_and_privacy_notice(ui: &mut Ui) {
    let font = theme::font(Weight::Regular, 12.0);
    let text_color = Color32::from_rgb(140, 144, 152);
    let underline_stroke = Stroke::new(1.0, Color32::from_rgb(140, 144, 152));

    let mut job = egui::text::LayoutJob::default();
    job.halign = Align::Center;

    let normal_fmt = egui::TextFormat {
        font_id: font.clone(),
        color: text_color,
        line_height: Some(20.0),
        ..Default::default()
    };
    let underline_fmt = egui::TextFormat {
        font_id: font.clone(),
        color: text_color,
        underline: underline_stroke,
        line_height: Some(20.0),
        ..Default::default()
    };

    job.append("By continuing, you agree to Splic's ", 0.0, normal_fmt.clone());
    job.append("Terms of", 0.0, underline_fmt.clone());
    job.append("\n", 0.0, normal_fmt.clone());
    job.append("Service", 0.0, underline_fmt.clone());
    job.append(" and ", 0.0, normal_fmt.clone());
    job.append("Privacy Policy", 0.0, underline_fmt);
    job.append(".", 0.0, normal_fmt);

    ui.vertical_centered(|ui| {
        ui.label(job);
    });
}

/// The off-white primary action (`site .btn-primary`): static light fill
/// that warms slightly on hover.
pub(crate) fn primary_button(ui: &mut Ui, label: &str) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 14.0);
    let text_width = measure(ui, label, &font, theme::TEXT_INVERSE);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new((text_width + 44.0).max(160.0), 40.0), Sense::click());

    let target = if response.hovered() { 1.0 } else { 0.0 };
    let t = theme::animate(
        ui.ctx(),
        id.with("primary-button"),
        target,
        theme::MOTION_FAST,
    );
    let fill = theme::lerp_color(theme::LIGHT, theme::LIGHT_HOVER, t);

    let radius = CornerRadius::same(CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        theme::TEXT_INVERSE,
    );

    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(3.0),
            radius,
            Stroke::new(2.0, theme::CORAL),
            StrokeKind::Outside,
        );
    }
    response
}

/// A row with a spinner and a status sentence, used while sign-in runs.
#[allow(dead_code)]
pub(crate) fn progress_row(ui: &mut Ui, text: &str) {
    let color = theme::TEXT_SECONDARY;
    let font = theme::font(Weight::Regular, 13.0);
    let width = measure(ui, text, &font, color) + 26.0;
    let (_id, rect) = ui.allocate_space(Vec2::new(width, 20.0));
    let spinner = egui::Spinner::new().size(14.0).color(theme::CORAL);
    spinner.paint_at(
        ui,
        Rect::from_center_size(
            Pos2::new(rect.left() + 7.0, rect.center().y),
            Vec2::splat(14.0),
        ),
    );
    ui.painter().text(
        Pos2::new(rect.left() + 22.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        color,
    );
}

/// A one-line success confirmation.
#[allow(dead_code)]
pub(crate) fn success_row(ui: &mut Ui, text: &str) {
    let color = theme::SUCCESS;
    let font = theme::font(Weight::Medium, 13.0);
    let width = measure(ui, text, &font, color) + 26.0;
    let (_id, rect) = ui.allocate_space(Vec2::new(width, 20.0));
    let center = Pos2::new(rect.left() + 7.0, rect.center().y);
    ui.painter()
        .circle_filled(center, 6.0, theme::fade(color, 0.18));
    ui.painter().text(
        Pos2::new(rect.left() + 22.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        color,
    );
}

/// A tinted panel describing a failure with the site's wording.
pub(crate) fn error_panel(ui: &mut Ui, copy: &ErrorCopy) {
    let accent = match copy.severity {
        Severity::Error => theme::CORAL,
        Severity::Warning => theme::WARNING,
        Severity::Info => theme::TEXT_SECONDARY,
    };
    egui::Frame::NONE
        .fill(theme::fade(accent, 0.09))
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                let title = egui::RichText::new(copy.title)
                    .font(theme::font(Weight::Medium, 13.0))
                    .color(accent);
                ui.add(egui::Label::new(title).wrap());
                ui.add_space(3.0);
                let description = egui::RichText::new(copy.description)
                    .font(theme::font(Weight::Regular, 12.0))
                    .color(theme::TEXT_SECONDARY);
                ui.add(egui::Label::new(description).wrap());
            });
        });
}

/// A quiet, single-line notice (keychain trouble, unverified session, …).
#[allow(dead_code)]
pub(crate) fn notice(ui: &mut Ui, text: &str) {
    let color = theme::WARNING;
    let font = theme::font(Weight::Regular, 12.0);
    ui.vertical_centered(|ui| {
        ui.add(
            egui::Label::new(egui::RichText::new(text).font(font).color(color)).wrap(),
        );
    });
}

/// A tiny status line: a dot plus muted text.
#[allow(dead_code)]
pub(crate) fn status_line(ui: &mut Ui, text: &str, color: Color32) {
    let font = theme::font(Weight::Regular, 11.0);
    let dot = 6.0;
    let gap = 7.0;
    let text_width = measure(ui, text, &font, color);
    let (_id, rect) = ui.allocate_space(Vec2::new(dot + gap + text_width, 16.0));
    let center = Pos2::new(rect.left() + dot * 0.5, rect.center().y);
    ui.painter().circle_filled(center, dot * 0.5, color);
    ui.painter().text(
        Pos2::new(rect.left() + dot + gap, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        color,
    );
}

/// A plain, quiet button for secondary actions (sign out, back).
pub(crate) fn quiet_button(ui: &mut Ui, label: &str) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 13.0);
    let width = measure(ui, label, &font, theme::TEXT_PRIMARY) + 26.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click());

    let target = if response.hovered() { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("quiet-button"), target, theme::MOTION_FAST);
    let fill = theme::lerp_color(Color32::TRANSPARENT, theme::SURFACE_ELEVATED, t);
    let edge = theme::lerp_color(theme::BORDER_DEFAULT, theme::BORDER_INTERACTIVE, t);

    let radius = CornerRadius::same(CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, edge),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        theme::TEXT_PRIMARY,
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(3.0),
            radius,
            Stroke::new(2.0, theme::TEXT_PRIMARY),
            StrokeKind::Outside,
        );
    }
    response
}

/// A quiet pill showing which account is signed in: an initial disc plus the
/// name, with the address underneath when we know it.
pub(crate) fn user_pill(ui: &mut Ui, name: &str, email: Option<&str>) {
    let two_lines = email.is_some();
    let height = if two_lines { 36.0 } else { 28.0 };
    let radius = CornerRadius::same(if two_lines { 18 } else { 14 });
    let avatar = height - 8.0;

    let name_font = theme::font(Weight::Medium, 13.0);
    let email_font = theme::font(Weight::Regular, 11.0);
    let text_width = measure(ui, name, &name_font, theme::TEXT_PRIMARY).max(
        email.map_or(0.0, |value| measure(ui, value, &email_font, theme::TEXT_SECONDARY)),
    );
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(text_width + avatar + 28.0, height),
        Sense::hover(),
    );

    ui.painter()
        .rect_filled(rect, radius, theme::SURFACE_RAISED);
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );

    let disc = Pos2::new(rect.left() + 4.0 + avatar * 0.5, rect.center().y);
    ui.painter()
        .circle_filled(disc, avatar * 0.5, theme::fade(theme::CORAL, 0.18));
    ui.painter().text(
        disc,
        Align2::CENTER_CENTER,
        name.chars().next().unwrap_or('?'),
        theme::font(Weight::SemiBold, 13.0),
        theme::CORAL,
    );

    let text_x = rect.left() + 4.0 + avatar + 10.0;
    if let Some(email) = email {
        ui.painter().text(
            Pos2::new(text_x, rect.center().y - 8.0),
            Align2::LEFT_CENTER,
            name,
            name_font,
            theme::TEXT_PRIMARY,
        );
        ui.painter().text(
            Pos2::new(text_x, rect.center().y + 9.0),
            Align2::LEFT_CENTER,
            email,
            email_font,
            theme::TEXT_SECONDARY,
        );
    } else {
        ui.painter().text(
            Pos2::new(text_x, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            name_font,
            theme::TEXT_PRIMARY,
        );
    }
}

/// Width of a chip's content plus padding.
fn chip_width(ui: &Ui, text: &str, font: &FontId, color: Color32) -> f32 {
    measure(ui, text, font, color) + 14.0
}

/// Width of `text` in `font`, without wrapping.
pub(crate) fn measure(ui: &Ui, text: &str, font: &FontId, color: Color32) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font.clone(), color)
        .size()
        .x
}

/// Accent-coloured primary button (indigo fill, white text).
pub(crate) fn accent_primary_button(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 14.0);
    let text_width = measure(ui, label, &font, theme::TEXT_ON_ACCENT);
    let size = Vec2::new((text_width + 36.0).max(120.0), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let target = if response.hovered() { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("accent-primary"), target, theme::MOTION_FAST);
    let fill = theme::lerp_color(theme::ACCENT, theme::ACCENT_HOVER, t);

    let radius = CornerRadius::same(CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        theme::TEXT_ON_ACCENT,
    );

    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            radius,
            Stroke::new(2.0, theme::ACCENT_HOVER),
            StrokeKind::Outside,
        );
    }
    response
}

/// Refined secondary button with accent-tinted hover.
pub(crate) fn refined_secondary_button(ui: &mut Ui, label: &str, height: f32) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 13.0);
    let text_width = measure(ui, label, &font, theme::TEXT_SECONDARY);
    let size = Vec2::new((text_width + 28.0).max(80.0), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let target = if response.hovered() { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("refined-secondary"), target, theme::MOTION_FAST);
    let fill = theme::lerp_color(Color32::TRANSPARENT, theme::SURFACE_HOVER, t);
    let stroke_color = theme::lerp_color(theme::BORDER_SUBTLE, theme::BORDER_INTERACTIVE, t);
    let text_color = theme::lerp_color(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, t);

    let radius = CornerRadius::same(CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().rect_stroke(rect, radius, Stroke::new(1.0, stroke_color), StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        text_color,
    );

    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            radius,
            Stroke::new(2.0, theme::ACCENT),
            StrokeKind::Outside,
        );
    }
    response
}

/// Nav button with accent underline active state.
pub(crate) fn refined_nav_button(ui: &mut Ui, label: &str, is_active: bool) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 13.0);
    let text_width = measure(ui, label, &font, theme::TEXT_PRIMARY);
    let size = Vec2::new(text_width + 20.0, 36.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let hovered = response.hovered();
    let target = if hovered || is_active { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("refined-nav"), target, theme::MOTION_FAST);

    let fill = if is_active {
        theme::SURFACE_SELECTED
    } else {
        theme::lerp_color(Color32::TRANSPARENT, theme::SURFACE_HOVER, t)
    };
    let text_color = if is_active {
        theme::TEXT_PRIMARY
    } else {
        theme::lerp_color(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, t)
    };

    let radius = CornerRadius::same(6);
    ui.painter().rect_filled(rect, radius, fill);

    // Active: 2px bottom accent line
    if is_active {
        let stripe = Rect::from_min_size(
            Pos2::new(rect.left() + 4.0, rect.bottom() - 2.0),
            Vec2::new(rect.width() - 8.0, 2.0),
        );
        ui.painter().rect_filled(stripe, CornerRadius::same(1), theme::ACCENT);
    }

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        text_color,
    );
    response
}

// ─────────────────────────────────────────────────────────────────────────────
// Monochrome Design System Components & Icons
// ─────────────────────────────────────────────────────────────────────────────

/// Splic Monochrome Primary Button (#F2F2F2 fill, #101010 dark text).
pub(crate) fn monochrome_primary_button(
    ui: &mut Ui,
    label: &str,
    height: f32,
    has_plus: bool,
) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 13.0);
    let text_width = measure(ui, label, &font, theme::BTN_PRIMARY_TEXT);
    let extra = if has_plus { 38.0 } else { 30.0 };
    let size = Vec2::new((text_width + extra).max(84.0), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let hovered = response.hovered();
    let target = if hovered { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("mono-btn"), target, theme::MOTION_FAST);
    let fill = theme::lerp_color(theme::BTN_PRIMARY, Color32::from_rgb(0xE5, 0xE5, 0xE5), t);

    let radius = CornerRadius::same(6);
    ui.painter().rect_filled(rect, radius, fill);

    if has_plus {
        let plus_pos = Pos2::new(rect.left() + 16.0, rect.center().y);
        draw_plus(ui.painter(), plus_pos, 7.0, theme::BTN_PRIMARY_TEXT);
        let text_pos = Pos2::new(rect.left() + 25.0, rect.center().y);
        ui.painter().text(
            text_pos,
            Align2::LEFT_CENTER,
            label,
            font,
            theme::BTN_PRIMARY_TEXT,
        );
    } else {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            font,
            theme::BTN_PRIMARY_TEXT,
        );
    }
    response
}

/// Full-width prominent primary button for the sidebar.
pub(crate) fn sidebar_primary_button(
    ui: &mut Ui,
    label: &str,
    width: f32,
    height: f32,
) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 13.0);
    let text_width = measure(ui, label, &font, theme::BTN_PRIMARY_TEXT);
    let size = Vec2::new(width, height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let hovered = response.hovered();
    let target = if hovered { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("sidebar-primary-btn"), target, theme::MOTION_FAST);
    let fill = theme::lerp_color(theme::BTN_PRIMARY, Color32::from_rgb(0xE5, 0xE5, 0xE5), t);

    let radius = CornerRadius::same(6);
    ui.painter().rect_filled(rect, radius, fill);

    let content_w = 7.0 + 8.0 + text_width;
    let content_left = rect.center().x - content_w * 0.5;

    let plus_center = Pos2::new(content_left + 3.5, rect.center().y);
    draw_plus(ui.painter(), plus_center, 7.0, theme::BTN_PRIMARY_TEXT);

    let text_pos = Pos2::new(content_left + 15.0, rect.center().y);
    ui.painter().text(
        text_pos,
        Align2::LEFT_CENTER,
        label,
        font,
        theme::BTN_PRIMARY_TEXT,
    );
    response
}

/// Splic Monochrome Secondary Button (Elevated surface #141414, border #252525, text #F2F2F2).
pub(crate) fn monochrome_secondary_button(
    ui: &mut Ui,
    label: &str,
    height: f32,
) -> egui::Response {
    let id = ui.next_auto_id();
    let font = theme::font(Weight::Medium, 13.0);
    let text_width = measure(ui, label, &font, theme::TEXT_PRIMARY);
    let size = Vec2::new((text_width + 28.0).max(76.0), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    let hovered = response.hovered();
    let target = if hovered { 1.0 } else { 0.0 };
    let t = theme::animate(ui.ctx(), id.with("mono-sec-btn"), target, theme::MOTION_FAST);
    let fill = theme::lerp_color(theme::SURFACE_ELEVATED, theme::SURFACE_SECONDARY, t);
    let stroke_color = theme::lerp_color(theme::BORDER_PRIMARY, Color32::from_rgb(0x38, 0x38, 0x38), t);

    let radius = CornerRadius::same(6);
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().rect_stroke(rect, radius, Stroke::new(1.0, stroke_color), StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        theme::TEXT_PRIMARY,
    );
    response
}

/// Monochrome interactive toggle switch for plugins.
pub(crate) fn monochrome_toggle(ui: &mut Ui, checked: &mut bool) -> egui::Response {
    let size = Vec2::new(32.0, 18.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }

    let radius = CornerRadius::same(9);
    let painter = ui.painter();
    if *checked {
        painter.rect_filled(rect, radius, theme::BTN_PRIMARY);
        let knob_center = Pos2::new(rect.right() - 9.0, rect.center().y);
        painter.circle_filled(knob_center, 6.0, theme::BTN_PRIMARY_TEXT);
    } else {
        painter.rect_filled(rect, radius, theme::SURFACE_SECONDARY);
        painter.rect_stroke(rect, radius, Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
        let knob_center = Pos2::new(rect.left() + 9.0, rect.center().y);
        painter.circle_filled(knob_center, 6.0, theme::TEXT_MUTED);
    }
    response
}

/// Draw a plus symbol centered at .
pub(crate) fn draw_plus(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    let half = size * 0.5;
    let stroke = Stroke::new(1.5, color);
    painter.line_segment([Pos2::new(center.x - half, center.y), Pos2::new(center.x + half, center.y)], stroke);
    painter.line_segment([Pos2::new(center.x, center.y - half), Pos2::new(center.x, center.y + half)], stroke);
}

/// Draw an upward arrow symbol (send icon).
pub(crate) fn draw_arrow_up(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    let half = size * 0.5;
    let stroke = Stroke::new(1.6, color);
    // Shaft
    painter.line_segment([Pos2::new(center.x, center.y + half), Pos2::new(center.x, center.y - half)], stroke);
    // Arrowhead
    painter.line_segment([Pos2::new(center.x - half * 0.7, center.y - half * 0.3), Pos2::new(center.x, center.y - half)], stroke);
    painter.line_segment([Pos2::new(center.x + half * 0.7, center.y - half * 0.3), Pos2::new(center.x, center.y - half)], stroke);
}

/// Draw a right-pointing play triangle.
pub(crate) fn draw_play_triangle(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    let half_h = size * 0.5;
    let half_w = size * 0.44;
    let shift_x = 0.8;
    let points = vec![
        Pos2::new(center.x - half_w + shift_x, center.y - half_h),
        Pos2::new(center.x + half_w + shift_x, center.y),
        Pos2::new(center.x - half_w + shift_x, center.y + half_h),
    ];
    painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Draw an agent 4-pointed sparkle icon.
pub(crate) fn draw_sparkle(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    let r_out = size * 0.5;
    let r_in = size * 0.16;
    let points = vec![
        Pos2::new(center.x, center.y - r_out),
        Pos2::new(center.x + r_in, center.y - r_in),
        Pos2::new(center.x + r_out, center.y),
        Pos2::new(center.x + r_in, center.y + r_in),
        Pos2::new(center.x, center.y + r_out),
        Pos2::new(center.x - r_in, center.y + r_in),
        Pos2::new(center.x - r_out, center.y),
        Pos2::new(center.x - r_in, center.y - r_in),
    ];
    painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Draw a search icon (magnifying glass).
pub(crate) fn draw_search_icon(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.35;
    let c = Pos2::new(center.x - 1.0, center.y - 1.0);
    painter.circle_stroke(c, r, Stroke::new(1.3, color));
    let handle_start = Pos2::new(c.x + r * 0.7, c.y + r * 0.7);
    let handle_end = Pos2::new(c.x + r * 1.5, c.y + r * 1.5);
    painter.line_segment([handle_start, handle_end], Stroke::new(1.3, color));
}

/// Draw a restrained monochrome navigation icon.
pub(crate) fn draw_nav_icon(painter: &egui::Painter, center: Pos2, kind: &str, color: Color32) {
    let stroke = Stroke::new(1.2, color);
    match kind {
        "dashboard" => {
            // 2x2 grid of small rounded rectangles
            let s = 4.0;
            let gap = 2.0;
            for dy in [-1.0, 1.0] {
                for dx in [-1.0, 1.0] {
                    let min = Pos2::new(center.x + dx * (s * 0.5 + gap * 0.5) - s * 0.5, center.y + dy * (s * 0.5 + gap * 0.5) - s * 0.5);
                    let rect = Rect::from_min_size(min, Vec2::splat(s));
                    painter.rect_stroke(rect, CornerRadius::same(1), stroke, StrokeKind::Inside);
                }
            }
        }
        "projects" => {
            // Folder icon
            let w = 13.0;
            let h = 10.0;
            let rect = Rect::from_center_size(Pos2::new(center.x, center.y + 1.0), Vec2::new(w, h));
            painter.rect_stroke(rect, CornerRadius::same(1), stroke, StrokeKind::Inside);
            // Tab on top
            let tab = Rect::from_min_size(Pos2::new(rect.left(), rect.top() - 2.5), Vec2::new(5.0, 2.5));
            painter.rect_filled(tab, CornerRadius::same(1), color);
        }
        "plugins" => {
            // Plug / modular square with pins
            let s = 9.0;
            let rect = Rect::from_center_size(center, Vec2::splat(s));
            painter.rect_stroke(rect, CornerRadius::same(2), stroke, StrokeKind::Inside);
            // Pins
            painter.line_segment([Pos2::new(rect.left() + 2.5, rect.top() - 2.5), Pos2::new(rect.left() + 2.5, rect.top())], stroke);
            painter.line_segment([Pos2::new(rect.right() - 2.5, rect.top() - 2.5), Pos2::new(rect.right() - 2.5, rect.top())], stroke);
        }
        "cloud" => {
            // Cloud outline
            let c = center;
            let base = Rect::from_min_max(Pos2::new(c.x - 6.0, c.y + 1.0), Pos2::new(c.x + 6.0, c.y + 4.5));
            painter.rect_filled(base, CornerRadius::same(2), Color32::TRANSPARENT);
            painter.line_segment([Pos2::new(c.x - 5.5, c.y + 4.0), Pos2::new(c.x + 5.5, c.y + 4.0)], stroke);
            painter.circle_stroke(Pos2::new(c.x - 3.0, c.y + 1.0), 3.0, stroke);
            painter.circle_stroke(Pos2::new(c.x + 2.0, c.y - 0.5), 3.8, stroke);
            painter.circle_stroke(Pos2::new(c.x + 5.0, c.y + 2.0), 2.0, stroke);
        }
        "settings" => {
            // Sliders / gear
            painter.line_segment([Pos2::new(center.x - 6.0, center.y - 3.5), Pos2::new(center.x + 6.0, center.y - 3.5)], stroke);
            painter.line_segment([Pos2::new(center.x - 6.0, center.y + 3.5), Pos2::new(center.x + 6.0, center.y + 3.5)], stroke);
            painter.circle_filled(Pos2::new(center.x - 2.0, center.y - 3.5), 2.2, color);
            painter.circle_filled(Pos2::new(center.x + 2.0, center.y + 3.5), 2.2, color);
        }
        _ => {
            painter.circle_stroke(center, 4.0, stroke);
        }
    }
}

/// Draw a subtle abstract project thumbnail placeholder (no large play icons).
pub(crate) fn draw_abstract_thumbnail(painter: &egui::Painter, rect: Rect, editor_name: &str) {
    let radius = CornerRadius::same(4);
    painter.rect_filled(rect, radius, Color32::from_rgb(0x16, 0x16, 0x16));
    painter.rect_stroke(rect, radius, Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);

    let inner = rect.shrink(3.0);
    match editor_name {
        "FilmCraft" => {
            let track_h = (inner.height() - 2.0) / 2.0;
            let top_track = Rect::from_min_size(inner.min, Vec2::new(inner.width(), track_h));
            let bot_track = Rect::from_min_size(
                Pos2::new(inner.min.x, inner.min.y + track_h + 2.0),
                Vec2::new(inner.width(), track_h),
            );
            painter.rect_filled(top_track, CornerRadius::same(1), Color32::from_rgb(0x22, 0x22, 0x22));
            painter.rect_filled(bot_track, CornerRadius::same(1), Color32::from_rgb(0x1D, 0x1D, 0x1D));

            let block1 = Rect::from_min_size(top_track.min, Vec2::new(top_track.width() * 0.45, track_h));
            painter.rect_filled(block1, CornerRadius::same(1), Color32::from_rgb(0x35, 0x35, 0x35));

            let block2 = Rect::from_min_size(
                Pos2::new(bot_track.min.x + bot_track.width() * 0.35, bot_track.min.y),
                Vec2::new(bot_track.width() * 0.45, track_h),
            );
            painter.rect_filled(block2, CornerRadius::same(1), Color32::from_rgb(0x2E, 0x2E, 0x2E));
        }
        "EffectCraft" => {
            painter.rect_filled(inner, CornerRadius::same(1), Color32::from_rgb(0x1E, 0x1E, 0x1E));
            let center = inner.center();
            let d = 4.0;
            let points = vec![
                Pos2::new(center.x, center.y - d),
                Pos2::new(center.x + d, center.y),
                Pos2::new(center.x, center.y + d),
                Pos2::new(center.x - d, center.y),
            ];
            painter.add(egui::Shape::convex_polygon(
                points,
                Color32::from_rgb(0x36, 0x36, 0x36),
                Stroke::new(1.0, Color32::from_rgb(0x44, 0x44, 0x44)),
            ));
            painter.line_segment(
                [Pos2::new(inner.left() + 3.0, center.y), Pos2::new(center.x - d, center.y)],
                Stroke::new(1.0, Color32::from_rgb(0x2D, 0x2D, 0x2D)),
            );
            painter.line_segment(
                [Pos2::new(center.x + d, center.y), Pos2::new(inner.right() - 3.0, center.y)],
                Stroke::new(1.0, Color32::from_rgb(0x2D, 0x2D, 0x2D)),
            );
        }
        _ => {
            painter.rect_filled(inner, CornerRadius::same(1), Color32::from_rgb(0x1E, 0x1E, 0x1E));
            let steps = 4;
            let bar_w = inner.width() / steps as f32;
            for i in 0..steps {
                let bar_rect = Rect::from_min_size(
                    Pos2::new(inner.min.x + i as f32 * bar_w, inner.min.y),
                    Vec2::new(bar_w - 1.0, inner.height()),
                );
                let shade = 0x24 + i as u8 * 9;
                painter.rect_filled(bar_rect, CornerRadius::same(1), Color32::from_rgb(shade, shade, shade));
            }
        }
    }
}
