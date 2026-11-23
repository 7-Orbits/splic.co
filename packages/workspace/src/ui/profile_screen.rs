//! Splic Desktop Profile & Settings Screen — Professional Monochrome Design.
//!
//! Three-column layout:
//! - Column 1 (280px): Account panel with avatar, user info, navigation menu, and Sign out.
//! - Column 2 (236px) & Column 3 (flex): Settings panel with internal vertical divider.
//!   - Column 2: Settings navigation (General, Appearance, Editor, Shortcuts, Updates, About).
//!   - Column 3: Detailed rows (44px tall, label on left, control on right, #1C1C1C dividers).
//!
//! When other account sections (Account/Profile, Plan, Billing, Usage) are chosen in Column 1,
//! they replace Columns 2 & 3 with a dedicated single wide panel.

use egui::{
    Align, Align2, Color32, CornerRadius, Event, Key, Layout, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use super::components::{
    draw_search_icon, measure, monochrome_primary_button, monochrome_secondary_button,
    monochrome_toggle,
};
use super::profile_mock::{
    default_general_settings, default_invoices, default_shortcuts, default_usage_stats,
    default_user_profile, BillingInvoice, GeneralSettings, ShortcutItem, UsageStat,
    UserProfileData,
};
use crate::ui::dashboard_screen::DashboardTab;
use crate::theme::{self, Weight};

// ── Color and Styling Tokens ──────────────────────────────────────────────────
const COLOR_APP_BG: Color32 = Color32::from_rgb(0x0C, 0x0C, 0x0C);
const COLOR_PANEL: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
const COLOR_ELEVATED: Color32 = Color32::from_rgb(0x18, 0x18, 0x18);
const COLOR_SELECTED_NAV: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1B);
const COLOR_HOVER_NAV: Color32 = Color32::from_rgb(0x15, 0x15, 0x15);
const COLOR_INPUT: Color32 = Color32::from_rgb(0x0E, 0x0E, 0x0E);
const COLOR_BORDER: Color32 = Color32::from_rgb(0x23, 0x23, 0x23);
const COLOR_BORDER_STRONG: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x2E);
const COLOR_BORDER_DIVIDER: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1C);
const COLOR_BORDER_UNSELECTED: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x2A);
const COLOR_TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
const COLOR_TEXT_SECONDARY: Color32 = Color32::from_rgb(0xA6, 0xA6, 0xA6);
const COLOR_TEXT_MUTED: Color32 = Color32::from_rgb(0x85, 0x85, 0x85);
const COLOR_SUCCESS_DOT: Color32 = Color32::from_rgb(0x5F, 0xD3, 0x8D);
const COLOR_ACCENT_SWATCH: Color32 = Color32::from_rgb(0xFF, 0x77, 0x7D);

// ─────────────────────────────────────────────────────────────────────────────
// NAVIGATION ENUMS
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccountNav {
    AccountProfile,
    Plan,
    Billing,
    UsageTokens,
    CloudStorage,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsNav {
    General,
    Appearance,
    Editor,
    KeyboardShortcuts,
    ApplicationUpdates,
    AboutHelp,
}

// ─────────────────────────────────────────────────────────────────────────────
// STATE
// ─────────────────────────────────────────────────────────────────────────────

pub(crate) struct ProfilePageState {
    pub(crate) account_nav: AccountNav,
    pub(crate) settings_nav: SettingsNav,
    pub(crate) user: UserProfileData,
    pub(crate) settings: GeneralSettings,
    pub(crate) shortcuts: Vec<ShortcutItem>,
    pub(crate) shortcut_search: String,
    pub(crate) capturing_shortcut_id: Option<&'static str>,
    pub(crate) shortcut_conflict_warning: Option<String>,
    pub(crate) checking_updates_timer: Option<f64>,
    pub(crate) show_sign_out_dialog: bool,
    pub(crate) copied_version_timer: Option<f64>,
    pub(crate) profile_saved_toast: bool,
    pub(crate) usage_used: u32,
    pub(crate) usage_total: u32,
    pub(crate) usage_stats: Vec<UsageStat>,
    pub(crate) invoices: Vec<BillingInvoice>,
}

impl Default for ProfilePageState {
    fn default() -> Self {
        let (used, total, stats) = default_usage_stats();
        Self {
            account_nav: AccountNav::Settings, // Selected by default
            settings_nav: SettingsNav::General, // Selected by default
            user: default_user_profile(),
            settings: default_general_settings(),
            shortcuts: default_shortcuts(),
            shortcut_search: String::new(),
            capturing_shortcut_id: None,
            shortcut_conflict_warning: None,
            checking_updates_timer: None,
            show_sign_out_dialog: false,
            copied_version_timer: None,
            profile_saved_toast: false,
            usage_used: used,
            usage_total: total,
            usage_stats: stats,
            invoices: default_invoices(),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// MAIN PROFILE PAGE RENDER ENTRY POINT
// ─────────────────────────────────────────────────────────────────────────────

pub(crate) fn render_profile_page(
    ui: &mut Ui,
    rect: Rect,
    state: &mut ProfilePageState,
    active_tab: &mut DashboardTab,
    previous_tab: DashboardTab,
) {
    // 1. Esc key handling: If capturing shortcut, cancel capture; otherwise go back to previous tab
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        if state.capturing_shortcut_id.is_some() {
            state.capturing_shortcut_id = None;
            state.shortcut_conflict_warning = None;
        } else if state.show_sign_out_dialog {
            state.show_sign_out_dialog = false;
        } else {
            *active_tab = previous_tab;
        }
    }

    // 2. Shortcut key capturing event listener
    if let Some(capturing_id) = state.capturing_shortcut_id {
        handle_shortcut_capture(ui, state, capturing_id);
    }

    // 3. Background fill
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, COLOR_APP_BG);

    // 4. Inner layout dimensions
    let pad_x = 24.0;
    let pad_y = 24.0;
    let inner_rect = rect.shrink2(Vec2::new(pad_x, pad_y));

    // Responsive: below 1100px screen width or narrow pane, stack account panel above settings panel
    let is_screen_narrow = ui.input(|i| i.raw.screen_rect.map_or(false, |r| r.width() < 1100.0));
    let is_stacked = inner_rect.width() < 780.0 || is_screen_narrow;

    let mut main_child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner_rect)
            .layout(Layout::top_down(Align::Min)),
    );

    if is_stacked {
        egui::ScrollArea::vertical()
            .id_salt("profile_stacked_scroll")
            .auto_shrink([false, false])
            .show(&mut main_child, |scroll| {
                let avail_w = scroll.available_width();
                render_account_panel(scroll, avail_w, state, active_tab);
                scroll.add_space(20.0);
                render_main_content(scroll, avail_w, state);
            });
    } else {
        const COL1_WIDTH: f32 = 280.0;
        const GAP: f32 = 20.0;
        let col1_rect = Rect::from_min_size(inner_rect.min, Vec2::new(COL1_WIDTH, inner_rect.height()));
        let content_rect = Rect::from_min_max(
            Pos2::new(inner_rect.left() + COL1_WIDTH + GAP, inner_rect.top()),
            inner_rect.max,
        );

        // Column 1: Account panel
        let mut col1_ui = main_child.new_child(
            egui::UiBuilder::new()
                .max_rect(col1_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        render_account_panel(&mut col1_ui, COL1_WIDTH, state, active_tab);

        // Columns 2 & 3: Settings or Selected Account View
        let mut content_ui = main_child.new_child(
            egui::UiBuilder::new()
                .max_rect(content_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        render_main_content(&mut content_ui, content_rect.width(), state);
    }

    // 5. Sign Out Confirmation Dialog modal overlay
    if state.show_sign_out_dialog {
        render_sign_out_dialog(ui, rect, state);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// COLUMN 1: ACCOUNT PANEL
// ─────────────────────────────────────────────────────────────────────────────

fn render_account_panel(
    ui: &mut Ui,
    width: f32,
    state: &mut ProfilePageState,
    active_tab: &mut DashboardTab,
) {
    let panel_min_h = 420.0;
    let (panel_rect, _) = ui.allocate_exact_size(Vec2::new(width, panel_min_h), Sense::hover());
    let painter = ui.painter().clone();

    // Panel background & border
    painter.rect_filled(panel_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        panel_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );

    let pad = 18.0;
    let inner_left = panel_rect.left() + pad;
    let inner_right = panel_rect.right() - pad;
    let content_w = inner_right - inner_left;

    // ── Top: 56px avatar circle, 1px #2E2E2E ring, full name, email ──────────
    let avatar_radius = 28.0;
    let avatar_center = Pos2::new(inner_left + avatar_radius, panel_rect.top() + pad + avatar_radius);
    painter.circle_filled(avatar_center, avatar_radius, COLOR_ELEVATED);
    painter.circle_stroke(avatar_center, avatar_radius, Stroke::new(1.0, COLOR_BORDER_STRONG));
    painter.text(
        avatar_center,
        Align2::CENTER_CENTER,
        &state.user.avatar_letter,
        theme::font(Weight::SemiBold, 18.0),
        COLOR_TEXT_PRIMARY,
    );

    let text_x = avatar_center.x + avatar_radius + 14.0;
    painter.text(
        Pos2::new(text_x, avatar_center.y - 12.0),
        Align2::LEFT_CENTER,
        &state.user.full_name,
        theme::font(Weight::SemiBold, 14.0),
        COLOR_TEXT_PRIMARY,
    );
    painter.text(
        Pos2::new(text_x, avatar_center.y + 10.0),
        Align2::LEFT_CENTER,
        &state.user.email,
        theme::font(Weight::Regular, 12.0),
        COLOR_TEXT_MUTED,
    );

    let mut cursor_y = avatar_center.y + avatar_radius + 18.0;

    // Divider
    painter.line_segment(
        [Pos2::new(inner_left, cursor_y), Pos2::new(inner_right, cursor_y)],
        Stroke::new(1.0, COLOR_BORDER),
    );
    cursor_y += 12.0;

    // ── Menu List ────────────────────────────────────────────────────────────
    let menu_items: &[(AccountNav, &str, bool, bool)] = &[
        (AccountNav::AccountProfile, "Account / Profile", false, false),
        (AccountNav::Plan, "Plan", true, false),
        (AccountNav::Billing, "Billing", false, false),
        (AccountNav::UsageTokens, "Usage & Tokens", false, false),
        (AccountNav::CloudStorage, "Cloud Storage", false, true),
        (AccountNav::Settings, "Settings", false, true),
    ];

    for &(nav, label, has_plan_tag, has_arrow) in menu_items {
        let is_selected = state.account_nav == nav;
        let btn_rect = Rect::from_min_size(Pos2::new(inner_left, cursor_y), Vec2::new(content_w, 34.0));
        let btn_resp = ui.interact(btn_rect, ui.id().with(format!("acc_menu_{label}")), Sense::click());

        if btn_resp.clicked() {
            if nav == AccountNav::CloudStorage {
                // Navigate to existing Cloud Library page
                *active_tab = DashboardTab::CloudLibrary;
            } else {
                state.account_nav = nav;
            }
        }

        let hovered = btn_resp.hovered();
        let bg_color = if is_selected {
            COLOR_SELECTED_NAV
        } else if hovered {
            COLOR_HOVER_NAV
        } else {
            Color32::TRANSPARENT
        };

        if bg_color != Color32::TRANSPARENT {
            painter.rect_filled(btn_rect, CornerRadius::same(7), bg_color);
        }

        let text_color = if is_selected || hovered {
            COLOR_TEXT_PRIMARY
        } else {
            COLOR_TEXT_SECONDARY
        };

        painter.text(
            Pos2::new(btn_rect.left() + 10.0, btn_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::font(Weight::Medium, 12.5),
            text_color,
        );

        // Plan tag: outlined "Standard" tag (white 1px border, mono 10px, NOT coral)
        if has_plan_tag {
            let tag_font = theme::font(Weight::Medium, 10.0);
            let tag_text = "Standard";
            let tag_tw = measure(ui, tag_text, &tag_font, COLOR_TEXT_PRIMARY);
            let tag_w = tag_tw + 12.0;
            let tag_h = 17.0;
            let tag_rect = Rect::from_min_size(
                Pos2::new(btn_rect.right() - tag_w - 8.0, btn_rect.center().y - tag_h * 0.5),
                Vec2::new(tag_w, tag_h),
            );
            painter.rect_stroke(
                tag_rect,
                CornerRadius::same(4),
                Stroke::new(1.0, COLOR_TEXT_PRIMARY),
                StrokeKind::Inside,
            );
            painter.text(
                tag_rect.center(),
                Align2::CENTER_CENTER,
                tag_text,
                tag_font,
                COLOR_TEXT_PRIMARY,
            );
        }

        // Small arrow icon for Cloud Storage and Settings
        if has_arrow {
            let arrow_pos = Pos2::new(btn_rect.right() - 12.0, btn_rect.center().y);
            let arrow_color = if is_selected { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED };
            let arrow_stroke = Stroke::new(1.2, arrow_color);
            painter.line_segment([Pos2::new(arrow_pos.x - 4.0, arrow_pos.y - 3.5), arrow_pos], arrow_stroke);
            painter.line_segment([arrow_pos, Pos2::new(arrow_pos.x - 4.0, arrow_pos.y + 3.5)], arrow_stroke);
        }

        cursor_y += 38.0;
    }

    cursor_y += 4.0;

    // Divider
    painter.line_segment(
        [Pos2::new(inner_left, cursor_y), Pos2::new(inner_right, cursor_y)],
        Stroke::new(1.0, COLOR_BORDER),
    );
    cursor_y += 12.0;

    // ── Sign Out Button ──────────────────────────────────────────────────────
    let so_rect = Rect::from_min_size(Pos2::new(inner_left, cursor_y), Vec2::new(content_w, 34.0));
    let so_resp = ui.interact(so_rect, ui.id().with("acc_menu_sign_out"), Sense::click());
    if so_resp.hovered() {
        painter.rect_filled(so_rect, CornerRadius::same(7), COLOR_HOVER_NAV);
    }
    if so_resp.clicked() {
        state.show_sign_out_dialog = true;
    }

    // Small sign-out icon (arrow leaving box)
    let icon_x = so_rect.left() + 10.0;
    let icon_y = so_rect.center().y;
    let icon_stroke = Stroke::new(1.3, COLOR_TEXT_PRIMARY);
    // Door/bracket outline
    painter.line_segment([Pos2::new(icon_x + 5.0, icon_y - 6.0), Pos2::new(icon_x, icon_y - 6.0)], icon_stroke);
    painter.line_segment([Pos2::new(icon_x, icon_y - 6.0), Pos2::new(icon_x, icon_y + 6.0)], icon_stroke);
    painter.line_segment([Pos2::new(icon_x, icon_y + 6.0), Pos2::new(icon_x + 5.0, icon_y + 6.0)], icon_stroke);
    // Arrow
    painter.line_segment([Pos2::new(icon_x + 4.0, icon_y), Pos2::new(icon_x + 12.0, icon_y)], icon_stroke);
    painter.line_segment([Pos2::new(icon_x + 9.0, icon_y - 3.0), Pos2::new(icon_x + 12.0, icon_y)], icon_stroke);
    painter.line_segment([Pos2::new(icon_x + 9.0, icon_y + 3.0), Pos2::new(icon_x + 12.0, icon_y)], icon_stroke);

    painter.text(
        Pos2::new(icon_x + 20.0, icon_y),
        Align2::LEFT_CENTER,
        "Sign out",
        theme::font(Weight::Medium, 12.5),
        COLOR_TEXT_PRIMARY,
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// COLUMNS 2 & 3: MAIN CONTENT SWITCHER
// ─────────────────────────────────────────────────────────────────────────────

fn render_main_content(ui: &mut Ui, width: f32, state: &mut ProfilePageState) {
    match state.account_nav {
        AccountNav::Settings => {
            render_settings_panel(ui, width, state);
        }
        AccountNav::AccountProfile => {
            render_account_profile_view(ui, width, state);
        }
        AccountNav::Plan => {
            render_plan_view(ui, width, state);
        }
        AccountNav::Billing => {
            render_billing_view(ui, width, state);
        }
        AccountNav::UsageTokens => {
            render_usage_view(ui, width, state);
        }
        AccountNav::CloudStorage => {}
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// COMBINED SETTINGS PANEL (Columns 2 & 3)
// ─────────────────────────────────────────────────────────────────────────────

fn render_settings_panel(ui: &mut Ui, width: f32, state: &mut ProfilePageState) {
    let panel_min_h = ui.available_height().max(520.0);
    let (panel_rect, _) = ui.allocate_exact_size(Vec2::new(width, panel_min_h), Sense::hover());
    let painter = ui.painter().clone();

    // Background & border
    painter.rect_filled(panel_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        panel_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );

    const COL2_WIDTH: f32 = 236.0;
    let col2_rect = Rect::from_min_max(
        panel_rect.min,
        Pos2::new(panel_rect.left() + COL2_WIDTH, panel_rect.bottom()),
    );
    let col3_rect = Rect::from_min_max(
        Pos2::new(panel_rect.left() + COL2_WIDTH, panel_rect.top()),
        panel_rect.max,
    );

    // Internal vertical divider between Column 2 and Column 3
    painter.line_segment(
        [col2_rect.right_top(), col2_rect.right_bottom()],
        Stroke::new(1.0, COLOR_BORDER_DIVIDER),
    );

    // ── Column 2: Settings Nav ───────────────────────────────────────────────
    let mut nav_child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(col2_rect.shrink2(Vec2::new(16.0, 18.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    render_settings_nav(&mut nav_child, state);

    // ── Column 3: Section Content ────────────────────────────────────────────
    let mut content_child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(col3_rect.shrink2(Vec2::new(24.0, 18.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    egui::ScrollArea::vertical()
        .id_salt("settings_section_scroll")
        .auto_shrink([false, false])
        .show(&mut content_child, |scroll| {
            match state.settings_nav {
                SettingsNav::General => render_section_general(scroll, state),
                SettingsNav::Appearance => render_section_appearance(scroll),
                SettingsNav::Editor => render_section_editor(scroll, state),
                SettingsNav::KeyboardShortcuts => render_section_shortcuts(scroll, state),
                SettingsNav::ApplicationUpdates => render_section_updates(scroll, state),
                SettingsNav::AboutHelp => render_section_about(scroll, state),
            }
        });
}

// ─────────────────────────────────────────────────────────────────────────────
// COLUMN 2: SETTINGS NAV
// ─────────────────────────────────────────────────────────────────────────────

fn render_settings_nav(ui: &mut Ui, state: &mut ProfilePageState) {
    // Label "SETTINGS" in mono 10.5px uppercase
    ui.label(
        egui::RichText::new("SETTINGS")
            .font(theme::font(Weight::SemiBold, 10.5))
            .color(COLOR_TEXT_MUTED),
    );
    ui.add_space(10.0);

    let nav_items: &[(SettingsNav, &str)] = &[
        (SettingsNav::General, "General"),
        (SettingsNav::Appearance, "Appearance"),
        (SettingsNav::Editor, "Editor"),
        (SettingsNav::KeyboardShortcuts, "Keyboard shortcuts"),
        (SettingsNav::ApplicationUpdates, "Application updates"),
        (SettingsNav::AboutHelp, "About & Help"),
    ];

    let avail_w = ui.available_width();

    for &(nav, label) in nav_items {
        let is_selected = state.settings_nav == nav;
        let item_h = 34.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, item_h), Sense::click());

        if resp.clicked() {
            state.settings_nav = nav;
            state.capturing_shortcut_id = None;
            state.shortcut_conflict_warning = None;
        }

        let p = ui.painter();
        let bg = if is_selected {
            COLOR_SELECTED_NAV
        } else if resp.hovered() {
            COLOR_HOVER_NAV
        } else {
            COLOR_PANEL
        };
        let stroke_color = if is_selected {
            COLOR_TEXT_PRIMARY
        } else {
            COLOR_BORDER_UNSELECTED
        };

        p.rect_filled(rect, CornerRadius::same(7), bg);
        p.rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.0, stroke_color), StrokeKind::Inside);

        let text_color = if is_selected || resp.hovered() {
            COLOR_TEXT_PRIMARY
        } else {
            COLOR_TEXT_SECONDARY
        };

        p.text(
            Pos2::new(rect.left() + 12.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::font(Weight::Medium, 12.5),
            text_color,
        );

        ui.add_space(6.0);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// COLUMN 3: SETTINGS SECTIONS
// ─────────────────────────────────────────────────────────────────────────────

// Section header helper
fn render_group_heading(ui: &mut Ui, title: &str) {
    ui.label(
        egui::RichText::new(title)
            .font(theme::font(Weight::SemiBold, 10.5))
            .color(COLOR_TEXT_MUTED),
    );
    ui.add_space(4.0);
}

// 44px settings row helper with thin divider
fn settings_row<R>(
    ui: &mut Ui,
    label: &str,
    description: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let avail_w = ui.available_width();
    let row_h = 44.0;
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, row_h), Sense::hover());
    let painter = ui.painter().clone();

    // Bottom thin divider
    painter.line_segment(
        [row_rect.left_bottom(), row_rect.right_bottom()],
        Stroke::new(1.0, COLOR_BORDER_DIVIDER),
    );

    // Left label
    if let Some(desc) = description {
        painter.text(
            Pos2::new(row_rect.left(), row_rect.top() + 10.0),
            Align2::LEFT_TOP,
            label,
            theme::font(Weight::Medium, 12.5),
            COLOR_TEXT_PRIMARY,
        );
        painter.text(
            Pos2::new(row_rect.left(), row_rect.top() + 26.0),
            Align2::LEFT_TOP,
            desc,
            theme::font(Weight::Regular, 10.5),
            COLOR_TEXT_MUTED,
        );
    } else {
        painter.text(
            Pos2::new(row_rect.left(), row_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::font(Weight::Medium, 12.5),
            COLOR_TEXT_PRIMARY,
        );
    }

    // Right control container
    let right_rect = Rect::from_min_max(
        Pos2::new(row_rect.center().x, row_rect.top()),
        row_rect.max,
    );
    let mut right_child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );

    add_contents(&mut right_child)
}

// ── General Section ───────────────────────────────────────────────────────────
fn render_section_general(ui: &mut Ui, state: &mut ProfilePageState) {
    render_group_heading(ui, "GENERAL");

    // 1. Language dropdown
    settings_row(ui, "Language", None, |r| {
        egui::ComboBox::from_id_salt("general_lang_combo")
            .selected_text(&state.settings.language)
            .width(130.0)
            .show_ui(r, |c| {
                for lang in ["English", "Hindi", "Spanish", "French", "German"] {
                    c.selectable_value(&mut state.settings.language, lang.to_string(), lang);
                }
            });
    });

    // 2. Launch on startup switch
    settings_row(ui, "Launch on startup", None, |r| {
        monochrome_toggle(r, &mut state.settings.launch_on_startup);
    });

    // 3. Default export folder
    settings_row(ui, "Default export folder", None, |r| {
        let (f_rect, f_resp) = r.allocate_exact_size(Vec2::new(140.0, 26.0), Sense::click());
        let p = r.painter();
        let bg = if f_resp.hovered() { COLOR_ELEVATED } else { COLOR_INPUT };
        p.rect_filled(f_rect, CornerRadius::same(5), bg);
        p.rect_stroke(f_rect, CornerRadius::same(5), Stroke::new(1.0, COLOR_BORDER), StrokeKind::Inside);
        p.text(
            f_rect.center(),
            Align2::CENTER_CENTER,
            &state.settings.default_export_folder,
            theme::font(Weight::Regular, 11.5),
            COLOR_TEXT_PRIMARY,
        );
    });

    ui.add_space(14.0);
    render_group_heading(ui, "EDITOR");

    // 4. Autosave interval
    settings_row(ui, "Autosave interval", None, |r| {
        egui::ComboBox::from_id_salt("general_autosave_combo")
            .selected_text(&state.settings.autosave_interval)
            .width(130.0)
            .show_ui(r, |c| {
                for opt in ["Off", "1 min", "2 min", "5 min", "10 min"] {
                    c.selectable_value(&mut state.settings.autosave_interval, opt.to_string(), opt);
                }
            });
    });

    // 5. Default frame rate
    settings_row(ui, "Default frame rate", None, |r| {
        egui::ComboBox::from_id_salt("general_framerate_combo")
            .selected_text(&state.settings.default_framerate)
            .width(130.0)
            .show_ui(r, |c| {
                for fps in ["24 fps", "25 fps", "30 fps", "50 fps", "60 fps"] {
                    c.selectable_value(&mut state.settings.default_framerate, fps.to_string(), fps);
                }
            });
    });

    ui.add_space(14.0);
    render_group_heading(ui, "UPDATES");

    // 6. Update status and Check now
    let is_checking = match state.checking_updates_timer {
        Some(end_time) => {
            let now = ui.input(|i| i.time);
            if now < end_time {
                ui.ctx().request_repaint();
                true
            } else {
                state.checking_updates_timer = None;
                false
            }
        }
        None => false,
    };

    let status_text = if is_checking {
        "Splic 1.3.0 · Checking..."
    } else {
        "Splic 1.3.0 · up to date"
    };

    settings_row(ui, status_text, None, |r| {
        if is_checking {
            r.add_enabled(false, egui::Button::new("Checking..."));
        } else if monochrome_secondary_button(r, "Check now", 28.0).clicked() {
            let now = r.input(|i| i.time);
            state.checking_updates_timer = Some(now + 1.2);
        }
    });

    ui.add_space(20.0);
}

// ── Appearance Section ────────────────────────────────────────────────────────
fn render_section_appearance(ui: &mut Ui) {
    render_group_heading(ui, "APPEARANCE");

    // 1. Theme row: "Dark" with small "Locked" tag (disabled)
    settings_row(ui, "Theme", None, |r| {
        r.horizontal(|h| {
            let tag_font = theme::font(Weight::Medium, 10.0);
            let tag_w = 46.0;
            let tag_h = 18.0;
            let (tag_rect, _) = h.allocate_exact_size(Vec2::new(tag_w, tag_h), Sense::hover());
            h.painter().rect_filled(tag_rect, CornerRadius::same(4), COLOR_ELEVATED);
            h.painter().rect_stroke(tag_rect, CornerRadius::same(4), Stroke::new(1.0, COLOR_BORDER), StrokeKind::Inside);
            h.painter().text(tag_rect.center(), Align2::CENTER_CENTER, "Locked", tag_font, COLOR_TEXT_MUTED);

            h.add_space(4.0);
            h.label(egui::RichText::new("Dark").font(theme::font(Weight::Medium, 12.5)).color(COLOR_TEXT_PRIMARY));
        });
    });

    // 2. Accent colour row: read-only swatch + mono "#FF777D"
    settings_row(ui, "Accent colour", None, |r| {
        r.horizontal(|h| {
            h.label(egui::RichText::new("#FF777D").font(theme::font(Weight::Regular, 11.5)).color(COLOR_TEXT_MUTED));
            h.add_space(6.0);
            let (swatch_rect, _) = h.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            h.painter().rect_filled(swatch_rect, CornerRadius::same(4), COLOR_ACCENT_SWATCH);
            h.painter().rect_stroke(swatch_rect, CornerRadius::same(4), Stroke::new(1.0, COLOR_BORDER_STRONG), StrokeKind::Inside);
        });
    });

    ui.add_space(14.0);
    // Muted note: Splic uses a fixed dark theme.
    ui.label(
        egui::RichText::new("Splic uses a fixed dark theme.")
            .font(theme::font(Weight::Regular, 12.0))
            .color(COLOR_TEXT_MUTED),
    );

    ui.add_space(20.0);
}

// ── Editor Section ────────────────────────────────────────────────────────────
fn render_section_editor(ui: &mut Ui, state: &mut ProfilePageState) {
    render_group_heading(ui, "EDITOR PREFERENCES");

    // 1. Autosave interval (shared state)
    settings_row(ui, "Autosave interval", None, |r| {
        egui::ComboBox::from_id_salt("editor_autosave_combo")
            .selected_text(&state.settings.autosave_interval)
            .width(130.0)
            .show_ui(r, |c| {
                for opt in ["Off", "1 min", "2 min", "5 min", "10 min"] {
                    c.selectable_value(&mut state.settings.autosave_interval, opt.to_string(), opt);
                }
            });
    });

    // 2. Default frame rate (shared state)
    settings_row(ui, "Default frame rate", None, |r| {
        egui::ComboBox::from_id_salt("editor_framerate_combo")
            .selected_text(&state.settings.default_framerate)
            .width(130.0)
            .show_ui(r, |c| {
                for fps in ["24 fps", "25 fps", "30 fps", "50 fps", "60 fps"] {
                    c.selectable_value(&mut state.settings.default_framerate, fps.to_string(), fps);
                }
            });
    });

    // 3. Default timeline zoom
    settings_row(ui, "Default timeline zoom", None, |r| {
        egui::ComboBox::from_id_salt("editor_zoom_combo")
            .selected_text(&state.settings.timeline_zoom)
            .width(130.0)
            .show_ui(r, |c| {
                for zoom in ["Fit", "50%", "100%", "200%"] {
                    c.selectable_value(&mut state.settings.timeline_zoom, zoom.to_string(), zoom);
                }
            });
    });

    // 4. Snap to clips switch
    settings_row(ui, "Snap to clips", None, |r| {
        monochrome_toggle(r, &mut state.settings.snap_to_clips);
    });

    ui.add_space(20.0);
}

// ── Keyboard Shortcuts Section ────────────────────────────────────────────────
fn render_section_shortcuts(ui: &mut Ui, state: &mut ProfilePageState) {
    render_group_heading(ui, "KEYBOARD SHORTCUTS");

    // Search bar & Reset to defaults row
    ui.horizontal(|h| {
        let search_w = (h.available_width() - 130.0).max(180.0);
        let search_h = 30.0;
        let (s_rect, _) = h.allocate_exact_size(Vec2::new(search_w, search_h), Sense::hover());
        let p = h.painter();
        p.rect_filled(s_rect, CornerRadius::same(6), COLOR_INPUT);
        p.rect_stroke(s_rect, CornerRadius::same(6), Stroke::new(1.0, COLOR_BORDER), StrokeKind::Inside);
        draw_search_icon(&p, Pos2::new(s_rect.left() + 12.0, s_rect.center().y), 10.0, COLOR_TEXT_MUTED);

        let input_rect = Rect::from_min_max(
            Pos2::new(s_rect.left() + 26.0, s_rect.top()),
            Pos2::new(s_rect.right() - 8.0, s_rect.bottom()),
        );
        let mut child = h.new_child(
            egui::UiBuilder::new()
                .max_rect(input_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.add(
            egui::TextEdit::singleline(&mut state.shortcut_search)
                .hint_text("Search shortcuts")
                .frame(egui::Frame::NONE)
                .font(theme::font(Weight::Regular, 12.0))
                .text_color(COLOR_TEXT_PRIMARY)
                .desired_width(input_rect.width()),
        );

        h.with_layout(Layout::right_to_left(Align::Center), |r| {
            if monochrome_secondary_button(r, "Reset to defaults", 28.0).clicked() {
                for s in &mut state.shortcuts {
                    s.keys = s.default_keys.to_string();
                }
                state.capturing_shortcut_id = None;
                state.shortcut_conflict_warning = None;
            }
        });
    });

    // Inline conflict warning if any
    if let Some(warning) = &state.shortcut_conflict_warning {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(format!("⚠️ {}", warning))
                .font(theme::font(Weight::Medium, 11.5))
                .color(Color32::from_rgb(0xE0, 0xB2, 0x5A)),
        );
    }

    ui.add_space(8.0);

    let query = state.shortcut_search.to_lowercase();
    let capturing_id = state.capturing_shortcut_id;

    for i in 0..state.shortcuts.len() {
        let (id, action, keys) = {
            let s = &state.shortcuts[i];
            (s.id, s.action, s.keys.clone())
        };

        if !query.is_empty() && !action.to_lowercase().contains(&query) && !keys.to_lowercase().contains(&query) {
            continue;
        }

        let is_capturing = capturing_id == Some(id);

        settings_row(ui, action, None, |r| {
            let chip_text = if is_capturing {
                "Press keys... (Esc cancels)"
            } else {
                &keys
            };

            let font = theme::font(Weight::Medium, 11.0);
            let tw = measure(r, chip_text, &font, COLOR_TEXT_PRIMARY);
            let chip_w = (tw + 16.0).max(46.0);
            let chip_h = 24.0;
            let (chip_rect, chip_resp) = r.allocate_exact_size(Vec2::new(chip_w, chip_h), Sense::click());

            if chip_resp.clicked() {
                if is_capturing {
                    state.capturing_shortcut_id = None;
                    state.shortcut_conflict_warning = None;
                } else {
                    state.capturing_shortcut_id = Some(id);
                    state.shortcut_conflict_warning = None;
                }
            }

            let p = r.painter();
            let fill = if is_capturing {
                COLOR_SELECTED_NAV
            } else if chip_resp.hovered() {
                COLOR_ELEVATED
            } else {
                COLOR_INPUT
            };
            let stroke_col = if is_capturing {
                COLOR_TEXT_PRIMARY
            } else if chip_resp.hovered() {
                COLOR_BORDER_STRONG
            } else {
                COLOR_BORDER
            };

            p.rect_filled(chip_rect, CornerRadius::same(5), fill);
            p.rect_stroke(chip_rect, CornerRadius::same(5), Stroke::new(1.0, stroke_col), StrokeKind::Inside);
            p.text(
                chip_rect.center(),
                Align2::CENTER_CENTER,
                chip_text,
                font,
                if is_capturing { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_SECONDARY },
            );
        });
    }

    ui.add_space(20.0);
}

// Key combination capturer
fn handle_shortcut_capture(ui: &Ui, state: &mut ProfilePageState, shortcut_id: &'static str) {
    ui.input(|i| {
        for event in &i.events {
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            {
                // Ignore escape (cancels)
                if matches!(key, Key::Escape) {
                    state.capturing_shortcut_id = None;
                    state.shortcut_conflict_warning = None;
                    return;
                }

                // Format combination
                let mut parts = Vec::new();
                if modifiers.ctrl || modifiers.command {
                    parts.push("Ctrl");
                }
                if modifiers.alt {
                    parts.push("Alt");
                }
                if modifiers.shift {
                    parts.push("Shift");
                }

                let key_name = format!("{key:?}");
                parts.push(&key_name);
                let new_combo = parts.join("+");

                // Check conflict with other shortcuts
                let conflict = state
                    .shortcuts
                    .iter()
                    .find(|s| s.id != shortcut_id && s.keys.eq_ignore_ascii_case(&new_combo));

                if let Some(other) = conflict {
                    state.shortcut_conflict_warning = Some(format!("Already used by {}", other.action));
                } else {
                    if let Some(s) = state.shortcuts.iter_mut().find(|s| s.id == shortcut_id) {
                        s.keys = new_combo;
                    }
                    state.capturing_shortcut_id = None;
                    state.shortcut_conflict_warning = None;
                }
            }
        }
    });
}

// ── Application Updates Section ───────────────────────────────────────────────
fn render_section_updates(ui: &mut Ui, state: &mut ProfilePageState) {
    render_group_heading(ui, "UPDATES & RELEASES");

    let is_checking = match state.checking_updates_timer {
        Some(end_time) => {
            let now = ui.input(|i| i.time);
            if now < end_time {
                ui.ctx().request_repaint();
                true
            } else {
                state.checking_updates_timer = None;
                false
            }
        }
        None => false,
    };

    let status_text = if is_checking {
        "Checking for updates..."
    } else {
        "Splic is up to date"
    };

    // 1. Current version with check now button
    settings_row(ui, "Current version", Some(status_text), |r| {
        r.horizontal(|h| {
            if is_checking {
                h.add_enabled(false, egui::Button::new("Checking..."));
            } else if monochrome_secondary_button(h, "Check now", 28.0).clicked() {
                let now = h.input(|i| i.time);
                state.checking_updates_timer = Some(now + 1.2);
            }
            h.add_space(8.0);
            h.label(egui::RichText::new("v1.3.0").font(theme::font(Weight::SemiBold, 12.0)).color(COLOR_TEXT_PRIMARY));
        });
    });

    // 2. Update automatically switch
    settings_row(ui, "Update automatically", None, |r| {
        monochrome_toggle(r, &mut state.settings.update_automatically);
    });

    // 3. Update channel dropdown
    settings_row(ui, "Release channel", None, |r| {
        egui::ComboBox::from_id_salt("updates_channel_combo")
            .selected_text(&state.settings.update_channel)
            .width(130.0)
            .show_ui(r, |c| {
                for ch in ["Stable", "Beta"] {
                    c.selectable_value(&mut state.settings.update_channel, ch.to_string(), ch);
                }
            });
    });

    ui.add_space(20.0);
}

// ── About & Help Section ──────────────────────────────────────────────────────
fn render_section_about(ui: &mut Ui, state: &mut ProfilePageState) {
    render_group_heading(ui, "ABOUT SPLIC");

    // Copy version info feedback timer
    let is_copied = match state.copied_version_timer {
        Some(end_time) => {
            let now = ui.input(|i| i.time);
            if now < end_time {
                ui.ctx().request_repaint();
                true
            } else {
                state.copied_version_timer = None;
                false
            }
        }
        None => false,
    };

    // 1. Version and build + Copy version info button
    settings_row(ui, "Splic Studio Desktop", Some("Version 1.3.0 (Build 2604)"), |r| {
        let btn_label = if is_copied { "Copied!" } else { "Copy version info" };
        if monochrome_secondary_button(r, btn_label, 28.0).clicked() {
            r.ctx().copy_text("Splic 1.3.0 (Build 2604) · Linux x86_64".into());
            let now = r.input(|i| i.time);
            state.copied_version_timer = Some(now + 2.0);
        }
    });

    // 2. Documentation link
    settings_row(ui, "Documentation", None, |r| {
        r.hyperlink_to(
            egui::RichText::new("Open guides ↗").font(theme::font(Weight::Medium, 12.0)).color(COLOR_TEXT_PRIMARY),
            "#docs",
        );
    });

    // 3. Contact support link
    settings_row(ui, "Contact support", None, |r| {
        r.hyperlink_to(
            egui::RichText::new("Get help ↗").font(theme::font(Weight::Medium, 12.0)).color(COLOR_TEXT_PRIMARY),
            "#support",
        );
    });

    // 4. Open source licenses link
    settings_row(ui, "Open source licenses", None, |r| {
        r.hyperlink_to(
            egui::RichText::new("View licenses ↗").font(theme::font(Weight::Medium, 12.0)).color(COLOR_TEXT_PRIMARY),
            "#licenses",
        );
    });

    ui.add_space(20.0);
}

// ─────────────────────────────────────────────────────────────────────────────
// OTHER ACCOUNT SECTIONS (Column 1 Selection)
// ─────────────────────────────────────────────────────────────────────────────

// ── Account / Profile View ────────────────────────────────────────────────────
fn render_account_profile_view(ui: &mut Ui, width: f32, state: &mut ProfilePageState) {
    let panel_min_h = 420.0;
    let (panel_rect, _) = ui.allocate_exact_size(Vec2::new(width, panel_min_h), Sense::hover());
    let painter = ui.painter().clone();

    painter.rect_filled(panel_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(panel_rect, CornerRadius::same(10), Stroke::new(1.0, COLOR_BORDER), StrokeKind::Inside);

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(panel_rect.shrink2(Vec2::new(28.0, 24.0)))
            .layout(Layout::top_down(Align::Min)),
    );

    render_group_heading(&mut child, "ACCOUNT / PROFILE");
    child.add_space(8.0);

    // Avatar preview
    child.horizontal(|h| {
        let (av_rect, _) = h.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        let p = h.painter();
        p.circle_filled(av_rect.center(), 28.0, COLOR_ELEVATED);
        p.circle_stroke(av_rect.center(), 28.0, Stroke::new(1.0, COLOR_BORDER_STRONG));
        p.text(
            av_rect.center(),
            Align2::CENTER_CENTER,
            &state.user.avatar_letter,
            theme::font(Weight::SemiBold, 18.0),
            COLOR_TEXT_PRIMARY,
        );
        h.add_space(14.0);
        h.vertical(|v| {
            v.label(egui::RichText::new(&state.user.full_name).font(theme::font(Weight::SemiBold, 15.0)).color(COLOR_TEXT_PRIMARY));
            v.label(egui::RichText::new(&state.user.email).font(theme::font(Weight::Regular, 12.0)).color(COLOR_TEXT_MUTED));
        });
    });

    child.add_space(20.0);

    // Editable Display Name
    child.label(egui::RichText::new("Display Name").font(theme::font(Weight::Medium, 12.5)).color(COLOR_TEXT_PRIMARY));
    child.add_space(4.0);
    let edit_w = 320.0_f32.min(child.available_width());
    let (name_rect, _) = child.allocate_exact_size(Vec2::new(edit_w, 32.0), Sense::hover());
    child.painter().rect_filled(name_rect, CornerRadius::same(6), COLOR_INPUT);
    child.painter().rect_stroke(name_rect, CornerRadius::same(6), Stroke::new(1.0, COLOR_BORDER), StrokeKind::Inside);

    let mut name_child = child.new_child(
        egui::UiBuilder::new()
            .max_rect(name_rect.shrink2(Vec2::new(10.0, 4.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    name_child.add(
        egui::TextEdit::singleline(&mut state.user.full_name)
            .font(theme::font(Weight::Regular, 12.5))
            .text_color(COLOR_TEXT_PRIMARY)
            .desired_width(edit_w - 20.0),
    );

    child.add_space(14.0);

    // Read-only email
    child.label(egui::RichText::new("Email Address").font(theme::font(Weight::Medium, 12.5)).color(COLOR_TEXT_PRIMARY));
    child.add_space(4.0);
    let (email_rect, _) = child.allocate_exact_size(Vec2::new(edit_w, 32.0), Sense::hover());
    child.painter().rect_filled(email_rect, CornerRadius::same(6), COLOR_INPUT);
    child.painter().rect_stroke(email_rect, CornerRadius::same(6), Stroke::new(1.0, COLOR_BORDER), StrokeKind::Inside);
    child.painter().text(
        Pos2::new(email_rect.left() + 10.0, email_rect.center().y),
        Align2::LEFT_CENTER,
        &state.user.email,
        theme::font(Weight::Regular, 12.0),
        COLOR_TEXT_MUTED,
    );

    child.add_space(20.0);

    // Save changes button (local state only)
    child.horizontal(|h| {
        if monochrome_primary_button(h, "Save changes", 32.0, false).clicked() {
            state.profile_saved_toast = true;
        }
        if state.profile_saved_toast {
            h.add_space(12.0);
            h.label(
                egui::RichText::new("✓ Changes saved")
                    .font(theme::font(Weight::Medium, 12.0))
                    .color(COLOR_SUCCESS_DOT),
            );
        }
    });
}

// ── Plan View ────────────────────────────────────────────────────────────────
fn render_plan_view(ui: &mut Ui, width: f32, _state: &mut ProfilePageState) {
    let panel_min_h = 420.0;
    let (panel_rect, _) = ui.allocate_exact_size(Vec2::new(width, panel_min_h), Sense::hover());
    let painter = ui.painter().clone();

    painter.rect_filled(panel_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(panel_rect, CornerRadius::same(10), Stroke::new(1.0, COLOR_BORDER), StrokeKind::Inside);

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(panel_rect.shrink2(Vec2::new(28.0, 24.0)))
            .layout(Layout::top_down(Align::Min)),
    );

    render_group_heading(&mut child, "SUBSCRIPTION PLAN");
    child.add_space(10.0);

    // Plan summary card
    let card_w = child.available_width();
    let (card_rect, _) = child.allocate_exact_size(Vec2::new(card_w, 150.0), Sense::hover());
    let p = child.painter();
    p.rect_filled(card_rect, CornerRadius::same(8), COLOR_ELEVATED);
    p.rect_stroke(card_rect, CornerRadius::same(8), Stroke::new(1.0, COLOR_BORDER_STRONG), StrokeKind::Inside);

    p.text(
        Pos2::new(card_rect.left() + 20.0, card_rect.top() + 18.0),
        Align2::LEFT_TOP,
        "Standard Creator Plan",
        theme::font(Weight::SemiBold, 16.0),
        COLOR_TEXT_PRIMARY,
    );
    p.text(
        Pos2::new(card_rect.left() + 20.0, card_rect.top() + 40.0),
        Align2::LEFT_TOP,
        "$19 / month · Billed monthly",
        theme::font(Weight::Regular, 12.0),
        COLOR_TEXT_MUTED,
    );

    let features = [
        "✓ Unlimited 4K 60fps renders & export",
        "✓ 10 GB high-speed cloud project sync",
        "✓ 100,000 monthly AI agent tokens",
        "✓ Full plugin catalog access",
    ];

    for (i, feat) in features.iter().enumerate() {
        p.text(
            Pos2::new(card_rect.left() + 20.0, card_rect.top() + 68.0 + i as f32 * 18.0),
            Align2::LEFT_TOP,
            feat,
            theme::font(Weight::Regular, 11.5),
            COLOR_TEXT_SECONDARY,
        );
    }

    child.add_space(20.0);

    // Manage plan button (visual only)
    monochrome_primary_button(&mut child, "Manage plan", 32.0, false);
}

// ── Billing View ─────────────────────────────────────────────────────────────
fn render_billing_view(ui: &mut Ui, width: f32, state: &mut ProfilePageState) {
    let panel_min_h = 420.0;
    let (panel_rect, _) = ui.allocate_exact_size(Vec2::new(width, panel_min_h), Sense::hover());
    let painter = ui.painter().clone();

    painter.rect_filled(panel_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(panel_rect, CornerRadius::same(10), Stroke::new(1.0, COLOR_BORDER), StrokeKind::Inside);

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(panel_rect.shrink2(Vec2::new(28.0, 24.0)))
            .layout(Layout::top_down(Align::Min)),
    );

    render_group_heading(&mut child, "BILLING & PAYMENT");
    child.add_space(8.0);

    settings_row(&mut child, "Current plan", None, |r| {
        r.label(egui::RichText::new("Standard Plan ($19/mo)").font(theme::font(Weight::Medium, 12.0)).color(COLOR_TEXT_PRIMARY));
    });

    settings_row(&mut child, "Next billing date", None, |r| {
        r.label(egui::RichText::new("December 1, 2026").font(theme::font(Weight::Regular, 12.0)).color(COLOR_TEXT_SECONDARY));
    });

    settings_row(&mut child, "Payment method", Some("Mastercard ending in 4242"), |r| {
        monochrome_secondary_button(r, "Update payment method", 28.0);
    });

    child.add_space(18.0);
    render_group_heading(&mut child, "INVOICE HISTORY");
    child.add_space(6.0);

    for inv in &state.invoices {
        let (inv_rect, _) = child.allocate_exact_size(Vec2::new(child.available_width(), 32.0), Sense::hover());
        let p = child.painter();
        p.text(Pos2::new(inv_rect.left(), inv_rect.center().y), Align2::LEFT_CENTER, inv.date, theme::font(Weight::Regular, 11.5), COLOR_TEXT_PRIMARY);
        p.text(Pos2::new(inv_rect.center().x, inv_rect.center().y), Align2::CENTER_CENTER, inv.amount, theme::font(Weight::Regular, 11.5), COLOR_TEXT_SECONDARY);
        p.text(Pos2::new(inv_rect.right(), inv_rect.center().y), Align2::RIGHT_CENTER, inv.status, theme::font(Weight::Medium, 11.5), COLOR_SUCCESS_DOT);
        p.line_segment([inv_rect.left_bottom(), inv_rect.right_bottom()], Stroke::new(1.0, COLOR_BORDER_DIVIDER));
        child.add_space(4.0);
    }
}

// ── Usage & Tokens View ───────────────────────────────────────────────────────
fn render_usage_view(ui: &mut Ui, width: f32, state: &mut ProfilePageState) {
    let panel_min_h = 420.0;
    let (panel_rect, _) = ui.allocate_exact_size(Vec2::new(width, panel_min_h), Sense::hover());
    let painter = ui.painter().clone();

    painter.rect_filled(panel_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(panel_rect, CornerRadius::same(10), Stroke::new(1.0, COLOR_BORDER), StrokeKind::Inside);

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(panel_rect.shrink2(Vec2::new(28.0, 24.0)))
            .layout(Layout::top_down(Align::Min)),
    );

    render_group_heading(&mut child, "USAGE & TOKENS");
    child.add_space(8.0);

    // Summary numbers
    child.label(
        egui::RichText::new("42,300 of 100,000 tokens used")
            .font(theme::font(Weight::SemiBold, 15.0))
            .color(COLOR_TEXT_PRIMARY),
    );
    child.add_space(2.0);
    child.label(
        egui::RichText::new("Resets automatically on December 1, 2026")
            .font(theme::font(Weight::Regular, 11.5))
            .color(COLOR_TEXT_MUTED),
    );
    child.add_space(12.0);

    // 4px white bar on #202020 track
    let track_w = child.available_width();
    let (bar_rect, _) = child.allocate_exact_size(Vec2::new(track_w, 4.0), Sense::hover());
    let p = child.painter();
    p.rect_filled(bar_rect, CornerRadius::same(2), Color32::from_rgb(0x20, 0x20, 0x20));

    let pct = (state.usage_used as f32 / state.usage_total as f32).clamp(0.0, 1.0);
    let fill_w = track_w * pct;
    let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 4.0));
    p.rect_filled(fill_rect, CornerRadius::same(2), COLOR_TEXT_PRIMARY);

    child.add_space(24.0);
    render_group_heading(&mut child, "USAGE BY FEATURE");
    child.add_space(8.0);

    for item in &state.usage_stats {
        let (row_rect, _) = child.allocate_exact_size(Vec2::new(child.available_width(), 36.0), Sense::hover());
        let pp = child.painter();
        pp.text(
            Pos2::new(row_rect.left(), row_rect.center().y),
            Align2::LEFT_CENTER,
            item.feature,
            theme::font(Weight::Medium, 12.0),
            COLOR_TEXT_PRIMARY,
        );
        pp.text(
            Pos2::new(row_rect.right(), row_rect.center().y),
            Align2::RIGHT_CENTER,
            item.label,
            theme::font(Weight::Regular, 11.5),
            COLOR_TEXT_MUTED,
        );
        pp.line_segment(
            [row_rect.left_bottom(), row_rect.right_bottom()],
            Stroke::new(1.0, COLOR_BORDER_DIVIDER),
        );
        child.add_space(4.0);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// SIGN OUT CONFIRMATION DIALOG MODAL
// ─────────────────────────────────────────────────────────────────────────────

fn render_sign_out_dialog(ui: &mut Ui, bounds: Rect, state: &mut ProfilePageState) {
    let painter = ui.painter().clone();

    // Dark backdrop overlay
    painter.rect_filled(bounds, CornerRadius::ZERO, Color32::from_black_alpha(180));

    let modal_w = 360.0_f32.min(bounds.width() - 32.0);
    let modal_h = 160.0;
    let modal_rect = Rect::from_center_size(bounds.center(), Vec2::new(modal_w, modal_h));

    painter.rect_filled(modal_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        modal_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );

    let inner = modal_rect.shrink2(Vec2::new(20.0, 18.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    child.label(
        egui::RichText::new("Sign out of Splic?")
            .font(theme::font(Weight::SemiBold, 16.0))
            .color(COLOR_TEXT_PRIMARY),
    );
    child.add_space(6.0);
    child.label(
        egui::RichText::new("Are you sure you want to sign out? You will need to sign in again to access cloud sync.")
            .font(theme::font(Weight::Regular, 12.0))
            .color(COLOR_TEXT_SECONDARY),
    );
    child.add_space(18.0);

    child.with_layout(Layout::right_to_left(Align::Center), |r| {
        if monochrome_primary_button(r, "Sign out", 30.0, false).clicked() {
            on_sign_out();
            state.show_sign_out_dialog = false;
        }
        r.add_space(8.0);
        if monochrome_secondary_button(r, "Cancel", 30.0).clicked() {
            state.show_sign_out_dialog = false;
        }
    });
}

/// Empty stub function called upon sign-out confirmation.
fn on_sign_out() {
    println!("[Splic Desktop] onSignOut() called - user confirmed sign out.");
}
