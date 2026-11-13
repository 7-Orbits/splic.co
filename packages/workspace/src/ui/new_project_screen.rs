//! New Project screen for Splic Desktop.
//!
//! Focused creation flow with:
//! - "← Home" back link to Dashboard
//! - Project name input with auto-focus, 80 char limit, amber error validation
//! - Workspace selector (FilmCraft & EffectCraft radio cards) with roving tabindex & 1/2 shortcuts
//! - "Start with" segmented control (Blank project vs Recent template dropdown)
//! - Action buttons (Cancel & Create project) with 600ms creating state
//! - Local stub creation calling `create_project` and navigating to the Editor route

use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Key, Layout, Pos2, Rect,
    Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, WidgetType,
};

use super::components::measure;
use super::workspaces_mock::{default_workspaces, WorkspaceIcon, WorkspaceItem};
use super::Action;
use crate::theme::{self, BrandAssets, Weight};
use crate::ui::dashboard_screen::DashboardTab;

// ── Theme palette constants ─────────────────────────────────────────────────
const COLOR_APP_BG: Color32 = Color32::from_rgb(0x0C, 0x0C, 0x0C);
const COLOR_CARD_BG: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
const COLOR_CARD_HOVER: Color32 = Color32::from_rgb(0x15, 0x15, 0x15);
const COLOR_CARD_SELECTED: Color32 = Color32::from_rgb(0x18, 0x18, 0x18);
const COLOR_INPUT_BG: Color32 = Color32::from_rgb(0x0E, 0x0E, 0x0E);
const COLOR_BORDER_DEFAULT: Color32 = Color32::from_rgb(0x23, 0x23, 0x23);
const COLOR_BORDER_STRONG: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x2E);
const COLOR_TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
const COLOR_TEXT_SECONDARY: Color32 = Color32::from_rgb(0xA6, 0xA6, 0xA6);
const COLOR_TEXT_MUTED: Color32 = Color32::from_rgb(0x85, 0x85, 0x85);
const COLOR_BTN_PRIMARY_BG: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
const COLOR_BTN_PRIMARY_TEXT: Color32 = Color32::from_rgb(0x0C, 0x0C, 0x0C);
const COLOR_ERROR_AMBER: Color32 = Color32::from_rgb(0xE0, 0xB2, 0x5A);

/// Payload passed to the creation stub.
#[derive(Debug, Clone)]
pub(crate) struct CreateProjectPayload {
    pub(crate) name: String,
    pub(crate) workspace_id: &'static str,
    pub(crate) template_id: Option<&'static str>,
}

/// Stub function called on project creation.
pub(crate) fn create_project(payload: &CreateProjectPayload) {
    log::info!(
        "create_project stub called: name='{}', workspace_id='{}', template_id={:?}",
        payload.name,
        payload.workspace_id,
        payload.template_id
    );
    println!(
        "create_project stub called: name='{}', workspace_id='{}', template_id={:?}",
        payload.name,
        payload.workspace_id,
        payload.template_id
    );
}

/// In-memory state for the New Project page.
pub(crate) struct NewProjectPageState {
    pub(crate) project_name: String,
    pub(crate) selected_workspace_id: &'static str,
    pub(crate) selected_template_id: Option<&'static str>,
    pub(crate) template_dropdown_open: bool,
    pub(crate) error_message: Option<String>,
    pub(crate) focus_name_input: bool,
    pub(crate) focused_workspace_index: usize,
    pub(crate) creating_since: Option<Instant>,
    pub(crate) toast_message: Option<(String, Instant)>,
    pub(crate) workspaces: Vec<WorkspaceItem>,
}

impl Default for NewProjectPageState {
    fn default() -> Self {
        Self {
            project_name: String::new(),
            selected_workspace_id: "filmcraft",
            selected_template_id: None,
            template_dropdown_open: false,
            error_message: None,
            focus_name_input: true,
            focused_workspace_index: 0,
            creating_since: None,
            toast_message: None,
            workspaces: default_workspaces(),
        }
    }
}

/// Render the complete New Project page inside the central workspace rect.
pub(crate) fn render_new_project_page(
    ui: &mut Ui,
    assets: &BrandAssets,
    rect: Rect,
    state: &mut NewProjectPageState,
    active_tab: &mut DashboardTab,
    action: &mut Option<Action>,
    previous_tab: DashboardTab,
) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, COLOR_APP_BG);

    // Check creating timer (600ms hold)
    if let Some(since) = state.creating_since {
        if since.elapsed() >= Duration::from_millis(600) {
            state.creating_since = None;
            let payload = CreateProjectPayload {
                name: state.project_name.trim().to_string(),
                workspace_id: state.selected_workspace_id,
                template_id: state.selected_template_id,
            };
            create_project(&payload);
            state.toast_message = Some(("Project created (stub)".into(), Instant::now()));

            // Navigate to editor route
            *action = Some(Action::OpenEditor);
        } else {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }
    }

    // Check toast expiration (2.0s)
    if let Some((_, since)) = &state.toast_message {
        if since.elapsed() >= Duration::from_secs(2) {
            state.toast_message = None;
        } else {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
    }

    // Keyboard events handling
    let is_typing_input = ui.ctx().egui_wants_keyboard_input();
    let input = ui.input(|i| i.clone());

    // Esc handling: close dropdown or cancel back to previous page
    if input.key_pressed(Key::Escape) {
        if state.template_dropdown_open {
            state.template_dropdown_open = false;
        } else {
            let target = if previous_tab != DashboardTab::NewProject {
                previous_tab
            } else {
                DashboardTab::Dashboard
            };
            *active_tab = target;
        }
    }

    // 1 and 2 shortcut keys for selecting workspaces (when not typing in name input)
    if !is_typing_input {
        if input.key_pressed(Key::Num1) {
            if state.selected_workspace_id != "filmcraft" {
                state.selected_workspace_id = "filmcraft";
                state.selected_template_id = None;
                state.focused_workspace_index = 0;
            }
        } else if input.key_pressed(Key::Num2) {
            if state.selected_workspace_id != "effectcraft" {
                state.selected_workspace_id = "effectcraft";
                state.selected_template_id = None;
                state.focused_workspace_index = 1;
            }
        }
    }

    // Roving arrow keys across workspaces when not focused inside text input
    if !is_typing_input {
        let prev_index = state.focused_workspace_index;
        if input.key_pressed(Key::ArrowLeft) || input.key_pressed(Key::ArrowUp) {
            if state.focused_workspace_index > 0 {
                state.focused_workspace_index -= 1;
            }
        } else if input.key_pressed(Key::ArrowRight) || input.key_pressed(Key::ArrowDown) {
            if state.focused_workspace_index + 1 < state.workspaces.len() {
                state.focused_workspace_index += 1;
            }
        }
        if state.focused_workspace_index != prev_index {
            if let Some(ws) = state.workspaces.get(state.focused_workspace_index) {
                if state.selected_workspace_id != ws.id {
                    state.selected_workspace_id = ws.id;
                    state.selected_template_id = None;
                }
            }
        }
    }

    // Enter create shortcut
    if input.key_pressed(Key::Enter) && !state.template_dropdown_open && state.creating_since.is_none() {
        trigger_create(state);
    }

    // Centered column layout: max-width 1040px, 40px vertical padding
    let max_col_w = 1040.0_f32;
    let available_w = (rect.width() - 48.0).max(320.0);
    let col_w = available_w.min(max_col_w);
    let pad_x = (rect.width() - col_w) * 0.5;

    let content_rect = Rect::from_min_max(
        Pos2::new(rect.left() + pad_x, rect.top() + 40.0),
        Pos2::new(rect.left() + pad_x + col_w, rect.bottom() - 40.0),
    );

    let mut child = ui.new_child(
        egui::UiBuilder::default()
            .max_rect(content_rect)
            .layout(Layout::top_down(Align::Min)),
    );

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            render_content(ui, assets, col_w, state, active_tab, previous_tab);
        });

    // Render toast notification if active
    if let Some((msg, _)) = &state.toast_message {
        let toast_font = theme::font(Weight::Medium, 13.0);
        let tw = measure(ui, msg, &toast_font, COLOR_TEXT_PRIMARY) + 32.0;
        let th = 36.0;
        let toast_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() - 48.0),
            Vec2::new(tw, th),
        );
        painter.rect_filled(toast_rect, CornerRadius::same(8), COLOR_CARD_SELECTED);
        painter.rect_stroke(
            toast_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, COLOR_BORDER_STRONG),
            StrokeKind::Inside,
        );
        painter.text(
            toast_rect.center(),
            Align2::CENTER_CENTER,
            msg,
            toast_font,
            COLOR_TEXT_PRIMARY,
        );
    }
}

/// Render the inner vertical flow of the New Project page.
fn render_content(
    ui: &mut Ui,
    assets: &BrandAssets,
    col_w: f32,
    state: &mut NewProjectPageState,
    active_tab: &mut DashboardTab,
    previous_tab: DashboardTab,
) {
    // 1. Back link: "← Home"
    let back_font = theme::font(Weight::Regular, 12.5);
    let back_text = "← Home";
    let back_w = measure(ui, back_text, &back_font, COLOR_TEXT_SECONDARY) + 4.0;
    let (back_rect, back_resp) = ui.allocate_exact_size(Vec2::new(back_w, 20.0), Sense::click());
    let back_hover = back_resp.hovered();
    let back_color = if back_hover {
        COLOR_TEXT_PRIMARY
    } else {
        COLOR_TEXT_SECONDARY
    };
    ui.painter().text(
        Pos2::new(back_rect.left(), back_rect.center().y),
        Align2::LEFT_CENTER,
        back_text,
        back_font,
        back_color,
    );
    if back_resp.clicked() {
        *active_tab = DashboardTab::Dashboard;
    }

    ui.add_space(16.0);

    // 2. Heading "New project" and subtitle
    let heading_font = theme::font(Weight::SemiBold, 28.0);
    ui.label(
        egui::RichText::new("New project")
            .font(heading_font)
            .color(COLOR_TEXT_PRIMARY),
    );
    ui.add_space(6.0);

    let subtitle_font = theme::font(Weight::Regular, 13.0);
    ui.label(
        egui::RichText::new(
            "Name it, pick a workspace, start creating. Everything opens inside Splic.",
        )
        .font(subtitle_font)
        .color(COLOR_TEXT_SECONDARY),
    );

    ui.add_space(28.0);

    // 3. Field label "Project name" and text input
    let label_font = theme::font(Weight::Medium, 13.0);
    ui.label(
        egui::RichText::new("Project name")
            .font(label_font)
            .color(COLOR_TEXT_PRIMARY),
    );
    ui.add_space(8.0);

    let input_w = col_w.min(560.0);
    let input_h = 44.0;
    let (input_rect, input_resp) =
        ui.allocate_exact_size(Vec2::new(input_w, input_h), Sense::click());

    let is_focused = ui.memory(|m| m.has_focus(input_resp.id));

    // Auto-focus on page load or when requested
    if state.focus_name_input {
        input_resp.request_focus();
        state.focus_name_input = false;
    }

    let input_painter = ui.painter();
    input_painter.rect_filled(input_rect, CornerRadius::same(9), COLOR_INPUT_BG);

    // Border and focus ring
    if is_focused {
        // 1px #F2F2F2 border plus 2px #F2F2F2 focus ring offset by 2px
        input_painter.rect_stroke(
            input_rect,
            CornerRadius::same(9),
            Stroke::new(1.0, COLOR_TEXT_PRIMARY),
            StrokeKind::Inside,
        );
        let ring_rect = input_rect.expand(2.0);
        input_painter.rect_stroke(
            ring_rect,
            CornerRadius::same(11),
            Stroke::new(2.0, COLOR_TEXT_PRIMARY),
            StrokeKind::Outside,
        );
    } else {
        input_painter.rect_stroke(
            input_rect,
            CornerRadius::same(9),
            Stroke::new(1.0, COLOR_BORDER_STRONG),
            StrokeKind::Inside,
        );
    }

    // Editable text
    let mut edit_ui = ui.new_child(
        egui::UiBuilder::default()
            .max_rect(input_rect.shrink2(Vec2::new(14.0, 10.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );

    let text_edit = egui::TextEdit::singleline(&mut state.project_name)
        .id(input_resp.id)
        .hint_text(
            egui::RichText::new("Untitled project")
                .color(COLOR_TEXT_MUTED)
                .font(theme::font(Weight::Regular, 13.5)),
        )
        .frame(egui::Frame::NONE)
        .font(theme::font(Weight::Regular, 13.5))
        .text_color(COLOR_TEXT_PRIMARY)
        .desired_width(input_w - 28.0);

    let edit_resp = edit_ui.add(text_edit);

    // Character limit enforcement: max 80 characters
    if state.project_name.chars().count() > 80 {
        state.project_name = state.project_name.chars().take(80).collect();
    }

    // Clear error on input change
    if edit_resp.changed() && state.error_message.is_some() {
        state.error_message = None;
    }

    // Inline error display: #E0B25A amber text and a small dot
    if let Some(err) = &state.error_message {
        ui.add_space(6.0);
        ui.horizontal(|h| {
            let (dot_rect, _) = h.allocate_exact_size(Vec2::new(6.0, 14.0), Sense::hover());
            h.painter()
                .circle_filled(dot_rect.center(), 2.5, COLOR_ERROR_AMBER);
            h.add_space(4.0);
            h.label(
                egui::RichText::new(err)
                    .font(theme::font(Weight::Regular, 12.0))
                    .color(COLOR_ERROR_AMBER),
            );
        });
    }

    ui.add_space(28.0);

    // 4. Mono label: "CHOOSE A WORKSPACE · PRESS 1 / 2"
    let mono_label_font = FontId::new(10.5, egui::FontFamily::Monospace);
    ui.label(
        egui::RichText::new("CHOOSE A WORKSPACE · PRESS 1 / 2")
            .font(mono_label_font)
            .color(COLOR_TEXT_MUTED),
    );

    ui.add_space(12.0);

    // 5. Workspace cards grid (2-column, 20px gap; stacks below 900px)
    let is_stacked = col_w < 820.0;
    let card_gap = 20.0;
    let card_w = if is_stacked {
        col_w
    } else {
        ((col_w - card_gap) * 0.5).floor()
    };

    let workspaces = state.workspaces.clone();
    let current_selected_id = state.selected_workspace_id;
    let mut newly_selected_id = None;

    if is_stacked {
        for (idx, ws) in workspaces.iter().enumerate() {
            let is_sel = current_selected_id == ws.id;
            let is_key_focused = state.focused_workspace_index == idx;
            if render_workspace_card(ui, assets, ws, card_w, is_sel, is_key_focused) {
                newly_selected_id = Some(ws.id);
                state.focused_workspace_index = idx;
            }
            ui.add_space(16.0);
        }
    } else {
        ui.horizontal_top(|h| {
            for (idx, ws) in workspaces.iter().enumerate() {
                let is_sel = current_selected_id == ws.id;
                let is_key_focused = state.focused_workspace_index == idx;
                if render_workspace_card(h, assets, ws, card_w, is_sel, is_key_focused) {
                    newly_selected_id = Some(ws.id);
                    state.focused_workspace_index = idx;
                }
                if idx + 1 < workspaces.len() {
                    h.add_space(card_gap);
                }
            }
        });
    }

    if let Some(id) = newly_selected_id {
        if state.selected_workspace_id != id {
            state.selected_workspace_id = id;
            // Changing workspace resets template choice to Blank
            state.selected_template_id = None;
            state.template_dropdown_open = false;
        }
    }

    ui.add_space(32.0);

    // 6. Bottom row: "Start with" segmented control (left), Cancel & Create buttons (right)
    // Wraps below 860px
    let wrap_bottom = col_w < 780.0;

    if wrap_bottom {
        // Stacked vertically: segmented control on top, buttons below
        render_start_with_controls(ui, state);
        ui.add_space(16.0);
        ui.horizontal(|h| {
            render_action_buttons(h, state, active_tab, previous_tab);
        });
    } else {
        ui.horizontal(|h| {
            render_start_with_controls(h, state);

            h.with_layout(Layout::right_to_left(Align::Center), |r| {
                render_action_buttons(r, state, active_tab, previous_tab);
            });
        });
    }

    ui.add_space(24.0);

    // 7. Muted mono hint line
    #[cfg(target_os = "macos")]
    let hint_str = "Esc cancel · Enter create · Cmd+N from anywhere";
    #[cfg(not(target_os = "macos"))]
    let hint_str = "Esc cancel · Enter create · Ctrl+N from anywhere";

    let hint_font = FontId::new(11.5, egui::FontFamily::Monospace);
    ui.label(
        egui::RichText::new(hint_str)
            .font(hint_font)
            .color(COLOR_TEXT_MUTED),
    );
}

/// Render a single Workspace Card (button-style radio card).
fn render_workspace_card(
    ui: &mut Ui,
    assets: &BrandAssets,
    item: &WorkspaceItem,
    card_w: f32,
    is_selected: bool,
    is_key_focused: bool,
) -> bool {
    let padding = 16.0;
    let inner_w = card_w - padding * 2.0;

    // 16:9 aspect ratio image frame
    let img_h = (inner_w * (9.0 / 16.0)).round();

    // Card height calculation: header (32) + 12 + img + 14 + desc (20) + 6 + feature (16) + padding (32)
    let card_h = 32.0 + 12.0 + img_h + 14.0 + 20.0 + 6.0 + 16.0 + padding * 2.0;

    let (card_rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
    let is_hovered = resp.hovered();

    resp.widget_info(|| {
        WidgetInfo::labeled(
            WidgetType::RadioButton,
            true,
            format!("{} workspace preview", item.name),
        )
    });

    let painter = ui.painter();

    // Background & border
    let bg_color = if is_selected {
        COLOR_CARD_SELECTED
    } else if is_hovered {
        COLOR_CARD_HOVER
    } else {
        COLOR_CARD_BG
    };

    let border_color = if is_selected {
        COLOR_TEXT_PRIMARY
    } else if is_hovered {
        COLOR_BORDER_STRONG
    } else {
        COLOR_BORDER_DEFAULT
    };

    painter.rect_filled(card_rect, CornerRadius::same(12), bg_color);
    painter.rect_stroke(
        card_rect,
        CornerRadius::same(12),
        Stroke::new(1.0, border_color),
        StrokeKind::Inside,
    );

    // Focus visible ring
    if is_key_focused && !is_selected {
        let focus_rect = card_rect.expand(2.0);
        painter.rect_stroke(
            focus_rect,
            CornerRadius::same(14),
            Stroke::new(2.0, COLOR_TEXT_PRIMARY),
            StrokeKind::Outside,
        );
    }

    // Content inside card
    let mut cur_y = card_rect.top() + padding;
    let cur_x = card_rect.left() + padding;

    // Header row: 32px icon box, name, and right-aligned badge / pill
    let icon_box_rect = Rect::from_min_size(Pos2::new(cur_x, cur_y), Vec2::new(32.0, 32.0));
    painter.rect_filled(
        icon_box_rect,
        CornerRadius::same(8),
        Color32::from_rgb(0x14, 0x14, 0x14),
    );
    painter.rect_stroke(
        icon_box_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, COLOR_BORDER_STRONG),
        StrokeKind::Inside,
    );

    // Draw monochrome vector icon
    match item.icon {
        WorkspaceIcon::Play => {
            // White play triangle
            let c = icon_box_rect.center();
            let size = 6.0;
            let p1 = Pos2::new(c.x - size * 0.7, c.y - size);
            let p2 = Pos2::new(c.x - size * 0.7, c.y + size);
            let p3 = Pos2::new(c.x + size * 0.9, c.y);
            painter.add(egui::Shape::convex_polygon(
                vec![p1, p2, p3],
                COLOR_TEXT_PRIMARY,
                Stroke::NONE,
            ));
        }
        WorkspaceIcon::NodeDiamond => {
            // White diamond / node icon
            let c = icon_box_rect.center();
            let size = 6.5;
            let p1 = Pos2::new(c.x, c.y - size);
            let p2 = Pos2::new(c.x + size, c.y);
            let p3 = Pos2::new(c.x, c.y + size);
            let p4 = Pos2::new(c.x - size, c.y);
            painter.add(egui::Shape::convex_polygon(
                vec![p1, p2, p3, p4],
                COLOR_TEXT_PRIMARY,
                Stroke::NONE,
            ));
            painter.circle_filled(c, 2.0, Color32::from_rgb(0x14, 0x14, 0x14));
        }
    }

    // Workspace name
    let name_font = theme::font(Weight::SemiBold, 15.0);
    painter.text(
        Pos2::new(icon_box_rect.right() + 10.0, cur_y + 16.0),
        Align2::LEFT_CENTER,
        item.name,
        name_font,
        COLOR_TEXT_PRIMARY,
    );

    // Top-right badge / pill
    if is_selected {
        // "✓ Selected" pill: white background, #0C0C0C text, mono 10px
        let pill_font = FontId::new(10.0, egui::FontFamily::Monospace);
        let pill_text = "✓ Selected";
        let pill_w = measure(ui, pill_text, &pill_font, COLOR_BTN_PRIMARY_TEXT) + 14.0;
        let pill_rect = Rect::from_min_size(
            Pos2::new(card_rect.right() - padding - pill_w, cur_y + 5.0),
            Vec2::new(pill_w, 22.0),
        );
        painter.rect_filled(pill_rect, CornerRadius::same(4), COLOR_BTN_PRIMARY_BG);
        painter.text(
            pill_rect.center(),
            Align2::CENTER_CENTER,
            pill_text,
            pill_font,
            COLOR_BTN_PRIMARY_TEXT,
        );
    } else {
        // Keyboard number badge ("1" or "2" in small 1px outlined pill)
        let badge_font = FontId::new(11.0, egui::FontFamily::Monospace);
        let badge_rect = Rect::from_min_size(
            Pos2::new(card_rect.right() - padding - 22.0, cur_y + 5.0),
            Vec2::new(22.0, 22.0),
        );
        painter.rect_stroke(
            badge_rect,
            CornerRadius::same(4),
            Stroke::new(1.0, COLOR_BORDER_STRONG),
            StrokeKind::Inside,
        );
        painter.text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            item.shortcut_key,
            badge_font,
            COLOR_TEXT_MUTED,
        );
    }

    cur_y += 32.0 + 12.0;

    // Cover Image: 16:9 frame, rounded 8px corners, 1px #232323 border
    let img_rect = Rect::from_min_size(Pos2::new(cur_x, cur_y), Vec2::new(inner_w, img_h));
    let texture = item.thumbnail(assets);

    if texture.size()[0] > 1 && texture.size()[1] > 1 {
        // Render texture with object-fit: cover, maintaining 16:9
        painter.image(
            texture.id(),
            img_rect,
            Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );

        // Very subtle 12% black overlay at bottom edge
        let overlay_h = img_h * 0.28;
        let overlay_rect = Rect::from_min_max(
            Pos2::new(img_rect.left(), img_rect.bottom() - overlay_h),
            img_rect.max,
        );
        painter.rect_filled(
            overlay_rect,
            CornerRadius::same(8),
            Color32::from_black_alpha(31),
        );
    } else {
        // Fallback: #0E0E0E placeholder with small icon and workspace name
        painter.rect_filled(img_rect, CornerRadius::same(8), COLOR_INPUT_BG);
        painter.text(
            img_rect.center(),
            Align2::CENTER_CENTER,
            item.name,
            theme::font(Weight::Medium, 13.0),
            COLOR_TEXT_MUTED,
        );
    }

    // Border around image
    painter.rect_stroke(
        img_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, COLOR_BORDER_DEFAULT),
        StrokeKind::Inside,
    );

    cur_y += img_h + 14.0;

    // Description (13px, primary text #F2F2F2)
    let desc_font = theme::font(Weight::Regular, 13.0);
    painter.text(
        Pos2::new(cur_x, cur_y),
        Align2::LEFT_TOP,
        item.description,
        desc_font,
        COLOR_TEXT_PRIMARY,
    );

    cur_y += 20.0 + 6.0;

    // Feature line (11.5px mono, #858585)
    let feat_font = FontId::new(11.5, egui::FontFamily::Monospace);
    painter.text(
        Pos2::new(cur_x, cur_y),
        Align2::LEFT_TOP,
        item.feature_line,
        feat_font,
        COLOR_TEXT_MUTED,
    );

    resp.clicked()
}

/// Render the "Start with" segmented control and recent template dropdown.
fn render_start_with_controls(ui: &mut Ui, state: &mut NewProjectPageState) {
    ui.horizontal(|h| {
        let sw_font = theme::font(Weight::Regular, 13.0);
        h.label(
            egui::RichText::new("Start with")
                .font(sw_font)
                .color(COLOR_TEXT_SECONDARY),
        );
        h.add_space(8.0);

        // Segmented control box
        let is_blank = state.selected_template_id.is_none();
        let selected_ws = state
            .workspaces
            .iter()
            .find(|w| w.id == state.selected_workspace_id);
        let has_templates = selected_ws.map_or(false, |w| !w.templates.is_empty());

        let active_template_name = state
            .selected_template_id
            .and_then(|tid| {
                selected_ws
                    .and_then(|w| w.templates.iter().find(|t| t.id == tid).map(|t| t.name))
            })
            .unwrap_or("Recent template");

        // "Blank project" segmented button
        let btn_font = theme::font(Weight::Medium, 12.5);
        let blank_text = "Blank project";
        let blank_w = measure(h, blank_text, &btn_font, COLOR_TEXT_PRIMARY) + 20.0;
        let (blank_rect, blank_resp) =
            h.allocate_exact_size(Vec2::new(blank_w, 32.0), Sense::click());

        let blank_bg = if is_blank {
            COLOR_CARD_SELECTED
        } else if blank_resp.hovered() {
            COLOR_CARD_HOVER
        } else {
            COLOR_INPUT_BG
        };
        let blank_border = if is_blank {
            COLOR_BORDER_STRONG
        } else {
            COLOR_BORDER_DEFAULT
        };
        let blank_color = if is_blank {
            COLOR_TEXT_PRIMARY
        } else {
            COLOR_TEXT_SECONDARY
        };

        h.painter()
            .rect_filled(blank_rect, CornerRadius::same(6), blank_bg);
        h.painter().rect_stroke(
            blank_rect,
            CornerRadius::same(6),
            Stroke::new(1.0, blank_border),
            StrokeKind::Inside,
        );
        h.painter().text(
            blank_rect.center(),
            Align2::CENTER_CENTER,
            blank_text,
            btn_font.clone(),
            blank_color,
        );

        if blank_resp.clicked() {
            state.selected_template_id = None;
            state.template_dropdown_open = false;
        }

        h.add_space(4.0);

        // "Recent template" segmented dropdown button
        let tmpl_label = if is_blank {
            "Recent template ▾".to_string()
        } else {
            format!("{} ▾", active_template_name)
        };
        let tmpl_w = measure(h, &tmpl_label, &btn_font, COLOR_TEXT_PRIMARY) + 20.0;
        let (tmpl_rect, tmpl_resp) =
            h.allocate_exact_size(Vec2::new(tmpl_w, 32.0), Sense::click());

        let tmpl_bg = if !is_blank {
            COLOR_CARD_SELECTED
        } else if tmpl_resp.hovered() && has_templates {
            COLOR_CARD_HOVER
        } else {
            COLOR_INPUT_BG
        };
        let tmpl_border = if !is_blank {
            COLOR_BORDER_STRONG
        } else {
            COLOR_BORDER_DEFAULT
        };
        let tmpl_color = if !has_templates {
            COLOR_TEXT_MUTED
        } else if !is_blank {
            COLOR_TEXT_PRIMARY
        } else {
            COLOR_TEXT_SECONDARY
        };

        h.painter()
            .rect_filled(tmpl_rect, CornerRadius::same(6), tmpl_bg);
        h.painter().rect_stroke(
            tmpl_rect,
            CornerRadius::same(6),
            Stroke::new(1.0, tmpl_border),
            StrokeKind::Inside,
        );
        h.painter().text(
            tmpl_rect.center(),
            Align2::CENTER_CENTER,
            &tmpl_label,
            btn_font,
            tmpl_color,
        );

        if tmpl_resp.clicked() && has_templates {
            state.template_dropdown_open = !state.template_dropdown_open;
        }

        // Render template dropdown popup if open
        if state.template_dropdown_open && has_templates {
            let templates = selected_ws.map(|w| w.templates.clone()).unwrap_or_default();
            let pop_w = 200.0_f32.max(tmpl_w);
            let item_h = 32.0;
            let pop_h = item_h * templates.len() as f32 + 8.0;

            let pop_rect = Rect::from_min_size(
                Pos2::new(tmpl_rect.left(), tmpl_rect.bottom() + 4.0),
                Vec2::new(pop_w, pop_h),
            );

            // Pop layer
            let painter = h.painter();
            painter.rect_filled(
                pop_rect,
                CornerRadius::same(8),
                Color32::from_rgb(0x14, 0x14, 0x14),
            );
            painter.rect_stroke(
                pop_rect,
                CornerRadius::same(8),
                Stroke::new(1.0, COLOR_BORDER_STRONG),
                StrokeKind::Inside,
            );

            let mut pop_ui = h.new_child(
                egui::UiBuilder::default()
                    .max_rect(pop_rect.shrink(4.0))
                    .layout(Layout::top_down_justified(Align::Min)),
            );

            for t in templates {
                let is_cur = state.selected_template_id == Some(t.id);
                let (i_rect, i_resp) =
                    pop_ui.allocate_exact_size(Vec2::new(pop_w - 8.0, item_h), Sense::click());
                let i_hover = i_resp.hovered();

                let bg = if is_cur {
                    COLOR_CARD_SELECTED
                } else if i_hover {
                    COLOR_CARD_HOVER
                } else {
                    Color32::TRANSPARENT
                };
                pop_ui
                    .painter()
                    .rect_filled(i_rect, CornerRadius::same(4), bg);

                let color = if is_cur {
                    COLOR_TEXT_PRIMARY
                } else if i_hover {
                    COLOR_TEXT_PRIMARY
                } else {
                    COLOR_TEXT_SECONDARY
                };
                pop_ui.painter().text(
                    Pos2::new(i_rect.left() + 10.0, i_rect.center().y),
                    Align2::LEFT_CENTER,
                    t.name,
                    theme::font(Weight::Regular, 12.5),
                    color,
                );

                if i_resp.clicked() {
                    state.selected_template_id = Some(t.id);
                    state.template_dropdown_open = false;
                }
            }
        }
    });
}

/// Render the Cancel secondary button and Create project primary button.
fn render_action_buttons(
    ui: &mut Ui,
    state: &mut NewProjectPageState,
    active_tab: &mut DashboardTab,
    previous_tab: DashboardTab,
) {
    let btn_h = 36.0;
    let btn_radius = 7;

    // "Create project" primary button
    let is_creating = state.creating_since.is_some();
    let create_label = if is_creating {
        "Creating..."
    } else {
        "Create project"
    };
    let create_font = theme::font(Weight::Medium, 13.0);
    let create_w = measure(ui, create_label, &create_font, COLOR_BTN_PRIMARY_TEXT) + 28.0;

    let (create_rect, create_resp) =
        ui.allocate_exact_size(Vec2::new(create_w, btn_h), Sense::click());
    let create_hover = create_resp.hovered() && !is_creating;

    let create_bg = if is_creating {
        Color32::from_rgb(0xCC, 0xCC, 0xCC)
    } else if create_hover {
        Color32::from_rgb(0xE5, 0xE5, 0xE5)
    } else {
        COLOR_BTN_PRIMARY_BG
    };

    let painter = ui.painter().clone();
    painter.rect_filled(create_rect, CornerRadius::same(btn_radius), create_bg);
    painter.text(
        create_rect.center(),
        Align2::CENTER_CENTER,
        create_label,
        create_font,
        COLOR_BTN_PRIMARY_TEXT,
    );

    if create_resp.clicked() && !is_creating {
        trigger_create(state);
    }

    ui.add_space(8.0);

    // "Cancel" secondary button
    let cancel_label = "Cancel";
    let cancel_font = theme::font(Weight::Regular, 13.0);
    let cancel_w = measure(ui, cancel_label, &cancel_font, COLOR_TEXT_PRIMARY) + 24.0;

    let (cancel_rect, cancel_resp) =
        ui.allocate_exact_size(Vec2::new(cancel_w, btn_h), Sense::click());
    let cancel_hover = cancel_resp.hovered();

    let cancel_bg = if cancel_hover {
        COLOR_CARD_HOVER
    } else {
        COLOR_CARD_SELECTED
    };

    let cancel_painter = ui.painter().clone();
    cancel_painter.rect_filled(cancel_rect, CornerRadius::same(btn_radius), cancel_bg);
    cancel_painter.rect_stroke(
        cancel_rect,
        CornerRadius::same(btn_radius),
        Stroke::new(1.0, COLOR_BORDER_STRONG),
        StrokeKind::Inside,
    );
    cancel_painter.text(
        cancel_rect.center(),
        Align2::CENTER_CENTER,
        cancel_label,
        cancel_font,
        COLOR_TEXT_PRIMARY,
    );

    if cancel_resp.clicked() {
        let target = if previous_tab != DashboardTab::NewProject {
            previous_tab
        } else {
            DashboardTab::Dashboard
        };
        *active_tab = target;
    }
}

/// Validate name and trigger project creation flow.
fn trigger_create(state: &mut NewProjectPageState) {
    let trimmed = state.project_name.trim();
    if trimmed.is_empty() {
        state.error_message = Some("Give your project a name".to_string());
    } else {
        state.error_message = None;
        state.creating_since = Some(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_new_project_state() {
        let state = NewProjectPageState::default();
        assert!(state.project_name.is_empty());
        assert_eq!(state.selected_workspace_id, "filmcraft");
        assert_eq!(state.selected_template_id, None);
        assert!(!state.template_dropdown_open);
        assert_eq!(state.error_message, None);
        assert!(state.focus_name_input);
        assert_eq!(state.workspaces.len(), 2);
        assert_eq!(state.workspaces[0].id, "filmcraft");
        assert_eq!(state.workspaces[1].id, "effectcraft");
    }

    #[test]
    fn test_workspaces_mock_data() {
        let workspaces = default_workspaces();
        assert_eq!(workspaces.len(), 2);

        let film = &workspaces[0];
        assert_eq!(film.name, "FilmCraft");
        assert_eq!(film.shortcut_key, "1");
        assert_eq!(film.description, "Create and edit videos.");
        assert_eq!(film.feature_line, "Timeline · Multi-track · Cuts, audio, export");
        assert_eq!(film.templates.len(), 3);
        assert_eq!(film.templates[0].name, "Podcast Episode");
        assert_eq!(film.templates[1].name, "Interview Cut");
        assert_eq!(film.templates[2].name, "Vlog Starter");

        let fx = &workspaces[1];
        assert_eq!(fx.name, "EffectCraft");
        assert_eq!(fx.shortcut_key, "2");
        assert_eq!(fx.description, "Create motion graphics and visual effects.");
        assert_eq!(fx.feature_line, "Node graph · Keyframes · Compositing");
        assert_eq!(fx.templates.len(), 3);
        assert_eq!(fx.templates[0].name, "Lower Thirds Pack");
        assert_eq!(fx.templates[1].name, "Title Sequence");
        assert_eq!(fx.templates[2].name, "Glitch Transitions");
    }

    #[test]
    fn test_validation_empty_or_whitespace() {
        let mut state = NewProjectPageState::default();

        // Empty name
        state.project_name = "".to_string();
        trigger_create(&mut state);
        assert_eq!(state.error_message, Some("Give your project a name".to_string()));
        assert!(state.creating_since.is_none());

        // Whitespace only
        state.project_name = "    ".to_string();
        trigger_create(&mut state);
        assert_eq!(state.error_message, Some("Give your project a name".to_string()));
        assert!(state.creating_since.is_none());

        // Valid name
        state.project_name = "My Splic Film".to_string();
        trigger_create(&mut state);
        assert_eq!(state.error_message, None);
        assert!(state.creating_since.is_some());
    }

    #[test]
    fn test_create_project_stub() {
        let payload = CreateProjectPayload {
            name: "Test Doc".to_string(),
            workspace_id: "filmcraft",
            template_id: Some("podcast-episode"),
        };
        create_project(&payload);
    }
}
