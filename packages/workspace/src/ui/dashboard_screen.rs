//! Splic Desktop Dashboard screen — Professional Monochrome Design.
//!
//! Implements the complete Splic Dashboard matching the restrained black-and-white aesthetic:
//! - Top navigation bar: Splic logo, brand wordmark, Ctrl+K search bar, green Synced indicator, user profile avatar.
//! - Left sidebar: Prominent white New Project button, monochrome navigation items (Dashboard, Projects, Plugins, Cloud Library, Settings),
//!   Recent Projects with editor badges (FILM, FX, LIGHT), storage usage bar (2.4 / 10 GB), and Suggest a feature button.
//! - Main dashboard workspace:
//!   - Workspace header with Dashboard title, Open file, and New project actions.
//!   - Statistics overview panel with 4 equal sections: Projects, Total Runtime, Plugins, Render Queue.
//!   - Continue editing panel with Podcast Ep 42, FilmCraft badge, timecode 00:15:22:08, and Resume button.
//!   - Recent projects table with columns: Thumbnail, Name, Editor, Runtime, Modified, with hover highlights and row selection.
//!   - Splic Agent panel: Agent spark icon, Ready status, 3 suggested actions, and text input for edit commands.
//!   - Your Plugins panel: Gaming, Podcast, and Cinematic plugins with descriptions, active/inactive statuses, and local toggles.
//! - Bottom status bar: Agent ready, Cloud synced, GPU acceleration on, Proxy cache 1.2 GB, version v1.0.0.
//! - Modals: New Project creation dialog, Suggest a feature feedback modal, and user profile dropdown.

use egui::{
    Align, Align2, Color32, CornerRadius, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use super::components::{
    self, draw_abstract_thumbnail, draw_arrow_up, draw_nav_icon, draw_play_triangle,
    draw_search_icon, draw_sparkle, monochrome_primary_button, monochrome_secondary_button,
    monochrome_toggle,
};
use super::Action;
use crate::theme::{self, BrandAssets, Weight};

/// Navigation tabs accessible from the left sidebar or top bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DashboardTab {
    Dashboard,
    Projects,
    Plugins,
    CloudLibrary,
    Settings,
    Profile,
}

/// Available creative editor choices in the Splic ecosystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditorKind {
    FilmCraft,
    EffectCraft,
    LightCraft,
}

impl EditorKind {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::FilmCraft => "FilmCraft",
            Self::EffectCraft => "EffectCraft",
            Self::LightCraft => "LightCraft",
        }
    }

    pub(crate) fn indicator(&self) -> &'static str {
        match self {
            Self::FilmCraft => "FILM",
            Self::EffectCraft => "FX",
            Self::LightCraft => "LIGHT",
        }
    }

    pub(crate) fn role(&self) -> &'static str {
        match self {
            Self::FilmCraft => "Video editing",
            Self::EffectCraft => "Visual effects & motion graphics",
            Self::LightCraft => "Colour grading & finishing",
        }
    }
}

/// A recent creative project in the user's workspace.
#[derive(Debug, Clone)]
pub(crate) struct RecentProject {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) duration: String,
    pub(crate) last_edited: String,
    pub(crate) editor: EditorKind,
}

/// Installed or available plugin information.
#[derive(Debug, Clone)]
pub(crate) struct PluginItem {
    pub(crate) name: String,
    pub(crate) category: String,
    pub(crate) description: String,
    pub(crate) enabled: bool,
    pub(crate) version: String,
}

/// Suggested action item for the Splic Agent.
#[derive(Debug, Clone)]
pub(crate) struct SuggestedAction {
    pub(crate) text: String,
    pub(crate) badge: String,
}

/// In-memory state for the dashboard and its interactive components.
pub(crate) struct DashboardState {
    pub(crate) active_tab: DashboardTab,
    pub(crate) search_query: String,
    pub(crate) selected_project_id: Option<String>,
    pub(crate) recent_projects: Vec<RecentProject>,
    pub(crate) plugins: Vec<PluginItem>,
    pub(crate) suggested_actions: Vec<SuggestedAction>,
    pub(crate) agent_input: String,
    pub(crate) agent_last_response: Option<String>,
    pub(crate) open_file_toast: Option<String>,
    pub(crate) show_new_project_modal: bool,
    pub(crate) show_profile_menu: bool,
    pub(crate) show_feedback_modal: bool,
    pub(crate) feedback_submitted: bool,
    pub(crate) feedback_text: String,
    // New project modal form fields
    pub(crate) new_project_name: String,
    pub(crate) new_project_editor: EditorKind,
    // Full plugins page state
    pub(crate) plugins_page: super::plugins_screen::PluginsPageState,
    // Previous tab for Esc navigation
    pub(crate) previous_tab: DashboardTab,
    // Full profile & settings page state
    pub(crate) profile_page: super::profile_screen::ProfilePageState,
}

impl Default for DashboardState {
    fn default() -> Self {
        Self {
            active_tab: DashboardTab::Dashboard,
            search_query: String::new(),
            selected_project_id: Some("proj_podcast_42".into()),
            recent_projects: vec![
                RecentProject {
                    id: "proj_podcast_42".into(),
                    name: "Podcast Ep 42".into(),
                    duration: "45:10".into(),
                    last_edited: "2h ago".into(),
                    editor: EditorKind::FilmCraft,
                },
                RecentProject {
                    id: "proj_gaming_montage".into(),
                    name: "Gaming Montage".into(),
                    duration: "04:18".into(),
                    last_edited: "Yesterday".into(),
                    editor: EditorKind::EffectCraft,
                },
                RecentProject {
                    id: "proj_cinematic_trailer".into(),
                    name: "Cinematic Trailer".into(),
                    duration: "02:30".into(),
                    last_edited: "3 days ago".into(),
                    editor: EditorKind::LightCraft,
                },
                RecentProject {
                    id: "proj_interview_cut".into(),
                    name: "Interview Cut".into(),
                    duration: "18:05".into(),
                    last_edited: "1 week ago".into(),
                    editor: EditorKind::FilmCraft,
                },
            ],
            plugins: vec![
                PluginItem {
                    name: "Gaming".into(),
                    category: "Capture & Markers".into(),
                    description: "Capture & Markers".into(),
                    enabled: true,
                    version: "v1.2.0".into(),
                },
                PluginItem {
                    name: "Podcast".into(),
                    category: "Audio & Speech".into(),
                    description: "Audio & Speech".into(),
                    enabled: true,
                    version: "v2.0.4".into(),
                },
                PluginItem {
                    name: "Cinematic".into(),
                    category: "Colour & Finish".into(),
                    description: "Colour & Finish".into(),
                    enabled: false,
                    version: "v0.9.1".into(),
                },
            ],
            suggested_actions: vec![
                SuggestedAction {
                    text: "Remove silences from Podcast Ep 42".into(),
                    badge: "Podcast".into(),
                },
                SuggestedAction {
                    text: "Cut highlights from Gaming Montage".into(),
                    badge: "Gaming".into(),
                },
                SuggestedAction {
                    text: "Add film grain to Cinematic Trailer".into(),
                    badge: "Cinematic".into(),
                },
            ],
            agent_input: String::new(),
            agent_last_response: None,
            open_file_toast: None,
            show_new_project_modal: false,
            show_profile_menu: false,
            show_feedback_modal: false,
            feedback_submitted: false,
            feedback_text: String::new(),
            new_project_name: "Untitled Project".into(),
            new_project_editor: EditorKind::FilmCraft,
            plugins_page: super::plugins_screen::PluginsPageState::default(),
            previous_tab: DashboardTab::Dashboard,
            profile_page: super::profile_screen::ProfilePageState::default(),
        }
    }
}

pub(crate) struct DashboardScreen;

impl DashboardScreen {
    /// Render the main dashboard screen.
    pub(crate) fn show(
        ui: &mut Ui,
        assets: &BrandAssets,
        state: &mut DashboardState,
    ) -> Option<Action> {
        let mut action = None;
        let bounds = ui.available_rect_before_wrap();

        const TOP_BAR_HEIGHT: f32 = 48.0;
        const STATUS_BAR_HEIGHT: f32 = 28.0;
        let is_compact_width = bounds.width() < 860.0;
        let sidebar_width = if is_compact_width { 0.0 } else { 240.0 };

        // Partition the application window into the four major layout regions:
        let top_bar_rect = Rect::from_min_size(bounds.min, Vec2::new(bounds.width(), TOP_BAR_HEIGHT));
        let bottom_bar_rect = Rect::from_min_max(
            Pos2::new(bounds.left(), bounds.bottom() - STATUS_BAR_HEIGHT),
            bounds.max,
        );
        let sidebar_rect = Rect::from_min_max(
            Pos2::new(bounds.left(), bounds.top() + TOP_BAR_HEIGHT),
            Pos2::new(bounds.left() + sidebar_width, bounds.bottom() - STATUS_BAR_HEIGHT),
        );
        let workspace_rect = Rect::from_min_max(
            Pos2::new(bounds.left() + sidebar_width, bounds.top() + TOP_BAR_HEIGHT),
            Pos2::new(bounds.right(), bounds.bottom() - STATUS_BAR_HEIGHT),
        );

        // 1. Top Navigation Bar
        render_top_bar(ui, assets, top_bar_rect, state, &mut action);

        // 2. Left Sidebar (hidden below 860px)
        if sidebar_width > 0.0 {
            render_sidebar(ui, sidebar_rect, state);
        }

        // 3. Main Dashboard Workspace
        match state.active_tab {
            DashboardTab::Dashboard => {
                render_dashboard_workspace(ui, workspace_rect, state, &mut action);
            }
            DashboardTab::Projects => {
                render_projects_view(ui, workspace_rect, state);
            }
            DashboardTab::Plugins => {
                super::plugins_screen::render_plugins_page(
                    ui,
                    workspace_rect,
                    &mut state.plugins_page,
                    &mut state.active_tab,
                );
            }
            DashboardTab::CloudLibrary => {
                render_cloud_library_view(ui, workspace_rect, state);
            }
            DashboardTab::Settings => {
                render_settings_view(ui, workspace_rect, state);
            }
            DashboardTab::Profile => {
                super::profile_screen::render_profile_page(
                    ui,
                    workspace_rect,
                    &mut state.profile_page,
                    &mut state.active_tab,
                    state.previous_tab,
                );
            }
        }

        // 4. Bottom Status Bar
        render_status_bar(ui, bottom_bar_rect, state);

        // 5. Overlays: Dropdowns & Modals
        if state.show_profile_menu {
            render_profile_menu(ui, bounds, state, &mut action);
        }

        if state.show_new_project_modal {
            render_new_project_modal(ui, bounds, state);
        }

        if state.show_feedback_modal {
            render_feedback_modal(ui, bounds, state);
        }

        action
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 1. TOP NAVIGATION BAR
// ─────────────────────────────────────────────────────────────────────────────

fn render_top_bar(
    ui: &mut Ui,
    assets: &BrandAssets,
    rect: Rect,
    state: &mut DashboardState,
    _action: &mut Option<Action>,
) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_SIDEBAR);
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    // Left: Splic logo mark + brand wordmark
    let logo_h = 18.0;
    let logo_w = (logo_h * components::SPLIC_LOGO_ASPECT).round();
    let logo_pos = Pos2::new(rect.left() + 18.0, rect.center().y - logo_h * 0.5);
    let logo_rect = Rect::from_min_size(logo_pos, Vec2::new(logo_w, logo_h));
    painter.image(
        assets.logo.id(),
        logo_rect,
        components::SPLIC_LOGO_UV,
        Color32::WHITE,
    );

    let name_pos = Pos2::new(logo_rect.right() + 9.0, rect.center().y);
    painter.text(
        name_pos,
        Align2::LEFT_CENTER,
        "Splic",
        theme::font(Weight::SemiBold, 15.0),
        theme::TEXT_PRIMARY,
    );

    // Center: Search input field
    let search_w = 340.0_f32.min(rect.width() - 400.0).max(180.0);
    let search_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.center().y),
        Vec2::new(search_w, 28.0),
    );
    render_search_bar(ui, search_rect, state);

    // Right: Green sync indicator + User profile avatar button
    let right_x = rect.right() - 18.0;
    let avatar_radius = 13.0;
    let avatar_center = Pos2::new(right_x - avatar_radius, rect.center().y);
    let avatar_rect = Rect::from_center_size(avatar_center, Vec2::splat(avatar_radius * 2.0));
    let avatar_resp = ui
        .interact(avatar_rect, ui.id().with("topbar_avatar_btn"), Sense::click())
        .on_hover_text("Open profile");
    if avatar_resp.clicked() {
        if state.active_tab == DashboardTab::Profile {
            state.active_tab = state.previous_tab;
        } else {
            state.previous_tab = state.active_tab;
            state.active_tab = DashboardTab::Profile;
            state.profile_page.account_nav = super::profile_screen::AccountNav::Settings;
            state.profile_page.settings_nav = super::profile_screen::SettingsNav::General;
        }
        state.show_profile_menu = false;
    }

    let is_profile_active = state.active_tab == DashboardTab::Profile;
    let avatar_hover = avatar_resp.hovered() || state.show_profile_menu;
    let avatar_fill = if is_profile_active || avatar_hover {
        theme::SURFACE_SECONDARY
    } else {
        Color32::from_rgb(0x16, 0x16, 0x16)
    };
    let avatar_stroke = if is_profile_active {
        Stroke::new(1.0, Color32::from_rgb(0xF2, 0xF2, 0xF2))
    } else if avatar_hover {
        Stroke::new(1.0, theme::BORDER_INTERACTIVE)
    } else {
        Stroke::new(1.0, theme::BORDER_PRIMARY)
    };
    painter.circle_filled(avatar_center, avatar_radius, avatar_fill);
    painter.circle_stroke(avatar_center, avatar_radius, avatar_stroke);

    if avatar_resp.has_focus() {
        painter.circle_stroke(
            avatar_center,
            avatar_radius + 2.0,
            Stroke::new(2.0, Color32::from_rgb(0xF2, 0xF2, 0xF2)),
        );
    }

    painter.text(
        avatar_center,
        Align2::CENTER_CENTER,
        &state.profile_page.user.avatar_letter,
        theme::font(Weight::Medium, 11.5),
        theme::TEXT_PRIMARY,
    );

    // Synced status (green dot + text)
    let sync_font = theme::font(Weight::Regular, 12.0);
    let sync_text_w = components::measure(ui, "Synced", &sync_font, theme::TEXT_SECONDARY);
    let dot_r = 3.5;
    let dot_x = avatar_rect.left() - 20.0 - sync_text_w - 6.0 - dot_r;
    let dot_center = Pos2::new(dot_x, rect.center().y);
    painter.circle_filled(dot_center, dot_r, theme::STATUS_GREEN);

    let text_x = dot_x + dot_r + 6.0;
    painter.text(
        Pos2::new(text_x, rect.center().y),
        Align2::LEFT_CENTER,
        "Synced",
        sync_font,
        theme::TEXT_SECONDARY,
    );
}

fn render_search_bar(ui: &mut Ui, rect: Rect, state: &mut DashboardState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(6), theme::SURFACE_ELEVATED);
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    // Search icon on the left
    draw_search_icon(
        &painter,
        Pos2::new(rect.left() + 14.0, rect.center().y),
        11.5,
        theme::TEXT_MUTED,
    );

    // Ctrl K shortcut indicator badge on the right
    let kbd_rect = Rect::from_min_size(
        Pos2::new(rect.right() - 44.0, rect.center().y - 8.5),
        Vec2::new(38.0, 17.0),
    );
    painter.rect_filled(kbd_rect, CornerRadius::same(3), theme::SURFACE_SECONDARY);
    painter.rect_stroke(
        kbd_rect,
        CornerRadius::same(3),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );
    painter.text(
        kbd_rect.center(),
        Align2::CENTER_CENTER,
        "Ctrl K",
        theme::font(Weight::Medium, 9.5),
        theme::TEXT_MUTED,
    );

    // Single-line text edit in between
    let input_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 29.0, rect.top()),
        Pos2::new(rect.right() - 48.0, rect.bottom()),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(input_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let edit = egui::TextEdit::singleline(&mut state.search_query)
        .hint_text("Search projects, plugins, commands")
        .frame(egui::Frame::NONE)
        .font(theme::font(Weight::Regular, 12.0))
        .text_color(theme::TEXT_PRIMARY)
        .desired_width(input_rect.width());
    child.add(edit);
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. LEFT SIDEBAR
// ─────────────────────────────────────────────────────────────────────────────

fn render_sidebar(ui: &mut Ui, rect: Rect, state: &mut DashboardState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_SIDEBAR);
    painter.line_segment(
        [rect.right_top(), rect.right_bottom()],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    let pad_x = 12.0;
    let pad_top = 14.0;
    let content_w = rect.width() - pad_x * 2.0;

    // A. New Project button at the top (full-width prominent white primary button)
    let np_rect = Rect::from_min_size(
        Pos2::new(rect.left() + pad_x, rect.top() + pad_top),
        Vec2::new(content_w, 34.0),
    );
    let np_resp = ui.allocate_rect(np_rect, Sense::click());
    let np_hover = np_resp.hovered();
    let np_fill = if np_hover {
        Color32::from_rgb(0xE5, 0xE5, 0xE5)
    } else {
        theme::BTN_PRIMARY
    };
    painter.rect_filled(np_rect, CornerRadius::same(6), np_fill);

    let np_font = theme::font(Weight::Medium, 13.0);
    let np_text_w = components::measure(ui, "New Project", &np_font, theme::BTN_PRIMARY_TEXT);
    let total_content_w = 7.0 + 8.0 + np_text_w;
    let content_left = np_rect.center().x - total_content_w * 0.5;

    let plus_center = Pos2::new(content_left + 3.5, np_rect.center().y);
    components::draw_plus(&painter, plus_center, 7.0, theme::BTN_PRIMARY_TEXT);

    painter.text(
        Pos2::new(content_left + 15.0, np_rect.center().y),
        Align2::LEFT_CENTER,
        "New Project",
        np_font,
        theme::BTN_PRIMARY_TEXT,
    );

    if np_resp.clicked() {
        state.show_new_project_modal = true;
    }

    let mut cursor_y = np_rect.bottom() + 16.0;

    // B. Main Navigation Items
    let nav_items = [
        (DashboardTab::Dashboard, "Dashboard", "dashboard", None),
        (DashboardTab::Projects, "Projects", "projects", Some(state.recent_projects.len())),
        (DashboardTab::Plugins, "Plugins", "plugins", Some(state.plugins_page.installed_count())),
        (DashboardTab::CloudLibrary, "Cloud Library", "cloud", None),
        (DashboardTab::Settings, "Settings", "settings", None),
    ];

    for (tab, label, icon_kind, count) in nav_items {
        let is_active = state.active_tab == tab;
        let item_rect = Rect::from_min_size(
            Pos2::new(rect.left() + pad_x, cursor_y),
            Vec2::new(content_w, 32.0),
        );
        let resp = ui.interact(
            item_rect,
            ui.id().with(format!("sidebar_nav_{label}")),
            Sense::click(),
        );
        if resp.clicked() {
            state.active_tab = tab;
            state.show_profile_menu = false;
        }

        let hovered = resp.hovered();
        let bg_color = if is_active {
            theme::SURFACE_SECONDARY
        } else if hovered {
            theme::SURFACE_ELEVATED
        } else {
            Color32::TRANSPARENT
        };

        if bg_color != Color32::TRANSPARENT {
            painter.rect_filled(item_rect, CornerRadius::same(6), bg_color);
            if is_active {
                painter.rect_stroke(
                    item_rect,
                    CornerRadius::same(6),
                    Stroke::new(1.0, theme::BORDER_PRIMARY),
                    StrokeKind::Inside,
                );
            }
        }

        let icon_color = if is_active {
            theme::TEXT_PRIMARY
        } else if hovered {
            theme::TEXT_PRIMARY
        } else {
            theme::TEXT_MUTED
        };
        let text_color = if is_active {
            theme::TEXT_PRIMARY
        } else if hovered {
            theme::TEXT_PRIMARY
        } else {
            theme::TEXT_SECONDARY
        };

        // Restrained monochrome icon
        draw_nav_icon(
            &painter,
            Pos2::new(item_rect.left() + 14.0, item_rect.center().y),
            icon_kind,
            icon_color,
        );

        // Label
        painter.text(
            Pos2::new(item_rect.left() + 28.0, item_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::font(Weight::Medium, 13.0),
            text_color,
        );

        // Count badge if present (e.g. Projects 4, Plugins 3)
        if let Some(c) = count {
            let count_str = c.to_string();
            let count_font = theme::font(Weight::Medium, 10.5);
            let badge_w = 18.0;
            let badge_h = 16.0;
            let badge_rect = Rect::from_min_size(
                Pos2::new(item_rect.right() - badge_w - 6.0, item_rect.center().y - badge_h * 0.5),
                Vec2::new(badge_w, badge_h),
            );
            painter.rect_filled(badge_rect, CornerRadius::same(4), theme::SURFACE_ELEVATED);
            painter.rect_stroke(
                badge_rect,
                CornerRadius::same(4),
                Stroke::new(1.0, theme::BORDER_PRIMARY),
                StrokeKind::Inside,
            );
            painter.text(
                badge_rect.center(),
                Align2::CENTER_CENTER,
                &count_str,
                count_font,
                theme::TEXT_MUTED,
            );
        }

        cursor_y += 34.0;
    }

    cursor_y += 8.0;

    // Divider before recent projects
    painter.line_segment(
        [Pos2::new(rect.left() + pad_x, cursor_y), Pos2::new(rect.right() - pad_x, cursor_y)],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );
    cursor_y += 12.0;

    // C. Recent Projects List
    painter.text(
        Pos2::new(rect.left() + pad_x + 4.0, cursor_y),
        Align2::LEFT_TOP,
        "RECENT PROJECTS",
        theme::font(Weight::SemiBold, 10.0),
        theme::TEXT_MUTED,
    );
    cursor_y += 18.0;

    for proj in &state.recent_projects {
        let is_selected = state.selected_project_id.as_deref() == Some(&proj.id);
        let row_rect = Rect::from_min_size(
            Pos2::new(rect.left() + pad_x, cursor_y),
            Vec2::new(content_w, 38.0),
        );
        let row_resp = ui.interact(
            row_rect,
            ui.id().with(format!("sidebar_proj_{}", proj.id)),
            Sense::click(),
        );
        if row_resp.clicked() {
            state.selected_project_id = Some(proj.id.clone());
        }

        let hovered = row_resp.hovered();
        let bg_color = if is_selected {
            theme::SURFACE_SECONDARY
        } else if hovered {
            theme::SURFACE_ELEVATED
        } else {
            Color32::TRANSPARENT
        };

        if bg_color != Color32::TRANSPARENT {
            painter.rect_filled(row_rect, CornerRadius::same(5), bg_color);
            if is_selected {
                painter.rect_stroke(
                    row_rect,
                    CornerRadius::same(5),
                    Stroke::new(1.0, theme::BORDER_PRIMARY),
                    StrokeKind::Inside,
                );
            }
        }

        // Project name
        painter.text(
            Pos2::new(row_rect.left() + 8.0, row_rect.top() + 6.0),
            Align2::LEFT_TOP,
            &proj.name,
            theme::font(Weight::Medium, 12.0),
            if is_selected || hovered { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY },
        );

        // Last edited
        painter.text(
            Pos2::new(row_rect.left() + 8.0, row_rect.top() + 21.0),
            Align2::LEFT_TOP,
            &proj.last_edited,
            theme::font(Weight::Regular, 10.5),
            theme::TEXT_MUTED,
        );

        // Editor indicator badge (FILM, FX, LIGHT)
        let badge_str = proj.editor.indicator();
        let badge_w = 34.0;
        let badge_h = 16.0;
        let badge_rect = Rect::from_min_size(
            Pos2::new(row_rect.right() - badge_w - 6.0, row_rect.center().y - badge_h * 0.5),
            Vec2::new(badge_w, badge_h),
        );
        painter.rect_filled(badge_rect, CornerRadius::same(3), theme::SURFACE_ELEVATED);
        painter.rect_stroke(
            badge_rect,
            CornerRadius::same(3),
            Stroke::new(1.0, theme::BORDER_PRIMARY),
            StrokeKind::Inside,
        );
        painter.text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            badge_str,
            theme::font(Weight::Medium, 9.5),
            theme::TEXT_MUTED,
        );

        cursor_y += 40.0;
    }

    // D. Sidebar Bottom: Cloud storage usage + Suggest a feature
    let bottom_section_h = 88.0;
    let bottom_y = rect.bottom() - bottom_section_h - 10.0;

    // Divider
    painter.line_segment(
        [Pos2::new(rect.left() + pad_x, bottom_y), Pos2::new(rect.right() - pad_x, bottom_y)],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    // Storage Row
    let storage_y = bottom_y + 10.0;
    painter.text(
        Pos2::new(rect.left() + pad_x, storage_y),
        Align2::LEFT_TOP,
        "Storage",
        theme::font(Weight::Regular, 11.0),
        theme::TEXT_MUTED,
    );
    painter.text(
        Pos2::new(rect.right() - pad_x, storage_y),
        Align2::RIGHT_TOP,
        "2.4 / 10 GB",
        theme::font(Weight::Medium, 11.0),
        theme::TEXT_SECONDARY,
    );

    // Storage progress bar (24% filled)
    let bar_rect = Rect::from_min_size(
        Pos2::new(rect.left() + pad_x, storage_y + 16.0),
        Vec2::new(content_w, 4.0),
    );
    painter.rect_filled(bar_rect, CornerRadius::same(2), theme::SURFACE_ELEVATED);
    let fill_w = content_w * 0.24;
    let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 4.0));
    painter.rect_filled(fill_rect, CornerRadius::same(2), theme::TEXT_PRIMARY);

    // Suggest a feature card
    let feat_rect = Rect::from_min_size(
        Pos2::new(rect.left() + pad_x, storage_y + 28.0),
        Vec2::new(content_w, 36.0),
    );
    let feat_resp = ui.interact(feat_rect, ui.id().with("suggest_feature_btn"), Sense::click());
    if feat_resp.clicked() {
        state.show_feedback_modal = true;
    }
    let feat_hover = feat_resp.hovered();
    let feat_bg = if feat_hover {
        theme::SURFACE_SECONDARY
    } else {
        theme::SURFACE_ELEVATED
    };
    painter.rect_filled(feat_rect, CornerRadius::same(6), feat_bg);
    painter.rect_stroke(
        feat_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    painter.text(
        Pos2::new(feat_rect.left() + 10.0, feat_rect.top() + 6.0),
        Align2::LEFT_TOP,
        "Suggest a feature",
        theme::font(Weight::Medium, 11.5),
        if feat_hover { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY },
    );
    painter.text(
        Pos2::new(feat_rect.left() + 10.0, feat_rect.top() + 20.0),
        Align2::LEFT_TOP,
        "Help us improve Splic",
        theme::font(Weight::Regular, 10.0),
        theme::TEXT_MUTED,
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. MAIN DASHBOARD WORKSPACE
// ─────────────────────────────────────────────────────────────────────────────

fn render_dashboard_workspace(
    ui: &mut Ui,
    rect: Rect,
    state: &mut DashboardState,
    action: &mut Option<Action>,
) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_MAIN);

    let pad_x = 24.0;
    let pad_y = 20.0;
    let inner_rect = rect.shrink2(Vec2::new(pad_x, pad_y));

    let mut area_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner_rect)
            .layout(Layout::top_down(Align::Min)),
    );

    egui::ScrollArea::vertical()
        .id_salt("dashboard_main_scroll")
        .auto_shrink([false, false])
        .show(&mut area_ui, |scroll_ui| {
            let avail_w = scroll_ui.available_width();

            // ── A. Dashboard Header ──────────────────────────────────────────
            scroll_ui.label(
                egui::RichText::new("WORKSPACE")
                    .font(theme::font(Weight::SemiBold, 10.5))
                    .color(theme::TEXT_MUTED),
            );
            scroll_ui.add_space(2.0);

            // Aligned heading + right-side actions
            scroll_ui.horizontal(|h_ui| {
                h_ui.label(
                    egui::RichText::new("Dashboard")
                        .font(theme::font(Weight::SemiBold, 24.0))
                        .color(theme::TEXT_PRIMARY),
                );

                h_ui.with_layout(Layout::right_to_left(Align::Center), |r_ui| {
                    if monochrome_primary_button(r_ui, "New project", 32.0, true).clicked() {
                        state.show_new_project_modal = true;
                    }
                    r_ui.add_space(8.0);
                    if monochrome_secondary_button(r_ui, "Open file", 32.0).clicked() {
                        state.open_file_toast =
                            Some("File dialog opened (ready for media import)".into());
                    }
                });
            });

            if let Some(toast) = &state.open_file_toast {
                scroll_ui.add_space(6.0);
                scroll_ui.horizontal(|t_ui| {
                    t_ui.label(
                        egui::RichText::new(format!("• {toast}"))
                            .font(theme::font(Weight::Regular, 11.5))
                            .color(theme::STATUS_GREEN),
                    );
                });
            }

            scroll_ui.add_space(16.0);

            // ── Two Column Layout ────────────────────────────────────────────
            let col_gap = 18.0;
            let left_w = ((avail_w - col_gap) * 0.635).max(360.0);
            let right_w = (avail_w - col_gap - left_w).max(280.0);

            scroll_ui.horizontal(|grid_ui| {
                // Left Column: Statistics + Continue Editing + Recent Projects Table
                grid_ui.vertical(|left_ui| {
                    left_ui.set_width(left_w);

                    // B. Statistics Overview Panel
                    render_statistics_panel(left_ui, left_w, state);
                    left_ui.add_space(14.0);

                    // C. Continue Editing Panel
                    render_continue_editing_panel(left_ui, left_w, action);
                    left_ui.add_space(14.0);

                    // D. Recent Projects Table
                    render_recent_projects_table(left_ui, left_w, state, action);
                });

                grid_ui.add_space(col_gap);

                // Right Column: Splic Agent Panel + Your Plugins Panel
                grid_ui.vertical(|right_ui| {
                    right_ui.set_width(right_w);

                    // 7. Splic Agent Panel
                    render_splic_agent_panel(right_ui, right_w, state);
                    right_ui.add_space(14.0);

                    // 8. Your Plugins Panel
                    render_your_plugins_panel(right_ui, right_w, state);
                });
            });

            scroll_ui.add_space(20.0);
        });
}

// ─────────────────────────────────────────────────────────────────────────────
// 3.B STATISTICS OVERVIEW
// ─────────────────────────────────────────────────────────────────────────────

fn render_statistics_panel(ui: &mut Ui, width: f32, state: &DashboardState) {
    let height = 76.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter().clone();

    // Elevated surface + border
    painter.rect_filled(rect, CornerRadius::same(8), theme::SURFACE_ELEVATED);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    // 4 equally aligned sections
    let sec_w = rect.width() / 4.0;
    let active_plugins = state.plugins.iter().filter(|p| p.enabled).count();
    let total_plugins = state.plugins.len();
    let plugins_val = format!("{active_plugins}/{total_plugins}");
    let proj_count_str = state.recent_projects.len().to_string();

    let stats = [
        ("PROJECTS", proj_count_str.as_str(), "Across 3 editors"),
        ("TOTAL RUNTIME", "70:03", "All projects"),
        ("PLUGINS", plugins_val.as_str(), "Active"),
        ("RENDER QUEUE", "0 jobs", "Idle"),
    ];

    for (i, (label, val, desc)) in stats.iter().enumerate() {
        let sec_rect = Rect::from_min_size(
            Pos2::new(rect.min.x + i as f32 * sec_w, rect.min.y),
            Vec2::new(sec_w, height),
        );

        // Internal divider
        if i > 0 {
            painter.line_segment(
                [
                    Pos2::new(sec_rect.left(), rect.top() + 14.0),
                    Pos2::new(sec_rect.left(), rect.bottom() - 14.0),
                ],
                Stroke::new(1.0, theme::BORDER_SECONDARY),
            );
        }

        let inner_x = sec_rect.left() + 16.0;

        // Label
        painter.text(
            Pos2::new(inner_x, sec_rect.top() + 12.0),
            Align2::LEFT_TOP,
            *label,
            theme::font(Weight::Medium, 10.0),
            theme::TEXT_MUTED,
        );

        // Large readable number
        painter.text(
            Pos2::new(inner_x, sec_rect.top() + 27.0),
            Align2::LEFT_TOP,
            *val,
            theme::font(Weight::SemiBold, 22.0),
            theme::TEXT_PRIMARY,
        );

        // Description
        painter.text(
            Pos2::new(inner_x, sec_rect.top() + 54.0),
            Align2::LEFT_TOP,
            *desc,
            theme::font(Weight::Regular, 11.0),
            theme::TEXT_SECONDARY,
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 3.C CONTINUE EDITING PANEL
// ─────────────────────────────────────────────────────────────────────────────

fn render_continue_editing_panel(ui: &mut Ui, width: f32, action: &mut Option<Action>) {
    let height = 58.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter().clone();

    painter.rect_filled(rect, CornerRadius::same(8), theme::SURFACE_ELEVATED);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    // Play/resume icon in dark square
    let icon_box_size = 32.0;
    let icon_box_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 16.0 + icon_box_size * 0.5, rect.center().y),
        Vec2::splat(icon_box_size),
    );
    painter.rect_filled(icon_box_rect, CornerRadius::same(6), theme::SURFACE_SECONDARY);
    painter.rect_stroke(
        icon_box_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );
    draw_play_triangle(&painter, icon_box_rect.center(), 10.0, theme::TEXT_PRIMARY);

    // Text & Badges
    let text_x = icon_box_rect.right() + 14.0;
    let top_y = rect.top() + 12.0;

    // Small uppercase label: CONTINUE EDITING
    painter.text(
        Pos2::new(text_x, top_y),
        Align2::LEFT_TOP,
        "CONTINUE EDITING",
        theme::font(Weight::SemiBold, 9.5),
        theme::TEXT_MUTED,
    );

    let lbl_font = theme::font(Weight::SemiBold, 9.5);
    let lbl_w = components::measure(ui, "CONTINUE EDITING", &lbl_font, theme::TEXT_MUTED);

    // Project Name: Podcast Ep 42
    let name_x = text_x + lbl_w + 10.0;
    painter.text(
        Pos2::new(name_x, top_y - 1.0),
        Align2::LEFT_TOP,
        "Podcast Ep 42",
        theme::font(Weight::SemiBold, 13.5),
        theme::TEXT_PRIMARY,
    );

    let name_font = theme::font(Weight::SemiBold, 13.5);
    let name_w = components::measure(ui, "Podcast Ep 42", &name_font, theme::TEXT_PRIMARY);

    // Editor badge: FilmCraft
    let badge_rect = Rect::from_min_size(
        Pos2::new(name_x + name_w + 10.0, top_y - 1.0),
        Vec2::new(56.0, 16.0),
    );
    painter.rect_filled(badge_rect, CornerRadius::same(4), theme::SURFACE_SECONDARY);
    painter.rect_stroke(
        badge_rect,
        CornerRadius::same(4),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );
    painter.text(
        badge_rect.center(),
        Align2::CENTER_CENTER,
        "FilmCraft",
        theme::font(Weight::Medium, 10.0),
        theme::TEXT_SECONDARY,
    );

    // Bottom line: Last editing position: 00:15:22:08
    painter.text(
        Pos2::new(text_x, top_y + 19.0),
        Align2::LEFT_TOP,
        "Last editing position: 00:15:22:08",
        theme::font(Weight::Regular, 11.5),
        theme::TEXT_SECONDARY,
    );

    // Right: Resume button
    let btn_w = 78.0;
    let btn_h = 30.0;
    let btn_rect = Rect::from_min_size(
        Pos2::new(rect.right() - btn_w - 14.0, rect.center().y - btn_h * 0.5),
        Vec2::new(btn_w, btn_h),
    );
    let mut btn_child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(btn_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    if monochrome_primary_button(&mut btn_child, "Resume", btn_h, false).clicked() {
        *action = Some(Action::OpenEditor);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 3.D RECENT PROJECTS TABLE
// ─────────────────────────────────────────────────────────────────────────────

fn render_recent_projects_table(
    ui: &mut Ui,
    width: f32,
    state: &mut DashboardState,
    action: &mut Option<Action>,
) {
    let header_h = 42.0;
    let col_header_h = 30.0;
    let row_h = 48.0;
    let total_h = header_h + col_header_h + row_h * state.recent_projects.len() as f32;

    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::hover());
    let painter = ui.painter().clone();

    // Table container
    painter.rect_filled(rect, CornerRadius::same(8), theme::SURFACE_ELEVATED);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    // Panel Header: Title + project count & sorting info
    let title_pos = Pos2::new(rect.left() + 16.0, rect.top() + header_h * 0.5);
    painter.text(
        title_pos,
        Align2::LEFT_CENTER,
        "Recent projects",
        theme::font(Weight::SemiBold, 14.5),
        theme::TEXT_PRIMARY,
    );

    let count_info = format!("{} projects • Sorted by last modified", state.recent_projects.len());
    let count_pos = Pos2::new(rect.right() - 16.0, rect.top() + header_h * 0.5);
    painter.text(
        count_pos,
        Align2::RIGHT_CENTER,
        &count_info,
        theme::font(Weight::Regular, 11.5),
        theme::TEXT_MUTED,
    );

    // Divider below panel header
    let div1_y = rect.top() + header_h;
    painter.line_segment(
        [Pos2::new(rect.left(), div1_y), Pos2::new(rect.right(), div1_y)],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    // Column Layout:
    // Left pad: 16.0
    // Thumbnail: 72px
    // Name: flex (remaining width)
    // Editor: 100px
    // Runtime: 76px
    // Modified: 84px
    // Right pad: 16.0
    let thumb_w = 72.0;
    let editor_w = 100.0;
    let runtime_w = 76.0;
    let modified_w = 84.0;
    let fixed_cols = 16.0 + thumb_w + editor_w + runtime_w + modified_w + 16.0;
    let name_w = (rect.width() - fixed_cols).max(120.0);

    let col_thumb_x = rect.left() + 16.0;
    let col_name_x = col_thumb_x + thumb_w;
    let col_editor_x = col_name_x + name_w;
    let col_runtime_x = col_editor_x + editor_w;
    let col_modified_x = col_runtime_x + runtime_w;

    // Column Headers
    let col_y = div1_y + col_header_h * 0.5;
    let col_font = theme::font(Weight::SemiBold, 10.0);

    painter.text(
        Pos2::new(col_thumb_x, col_y),
        Align2::LEFT_CENTER,
        "THUMBNAIL",
        col_font.clone(),
        theme::TEXT_MUTED,
    );
    painter.text(
        Pos2::new(col_name_x, col_y),
        Align2::LEFT_CENTER,
        "NAME",
        col_font.clone(),
        theme::TEXT_MUTED,
    );
    painter.text(
        Pos2::new(col_editor_x, col_y),
        Align2::LEFT_CENTER,
        "EDITOR",
        col_font.clone(),
        theme::TEXT_MUTED,
    );
    painter.text(
        Pos2::new(col_runtime_x, col_y),
        Align2::LEFT_CENTER,
        "RUNTIME",
        col_font.clone(),
        theme::TEXT_MUTED,
    );
    painter.text(
        Pos2::new(col_modified_x, col_y),
        Align2::LEFT_CENTER,
        "MODIFIED",
        col_font,
        theme::TEXT_MUTED,
    );

    // Divider below column headers
    let div2_y = div1_y + col_header_h;
    painter.line_segment(
        [Pos2::new(rect.left(), div2_y), Pos2::new(rect.right(), div2_y)],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    // Rows
    for (i, proj) in state.recent_projects.iter().enumerate() {
        let row_top = div2_y + i as f32 * row_h;
        let row_rect = Rect::from_min_size(Pos2::new(rect.left(), row_top), Vec2::new(rect.width(), row_h));
        let row_resp = ui.interact(row_rect, ui.id().with(format!("table_row_{}", proj.id)), Sense::click());

        let is_selected = state.selected_project_id.as_deref() == Some(&proj.id);
        if row_resp.clicked() {
            state.selected_project_id = Some(proj.id.clone());
        }
        if row_resp.double_clicked() {
            *action = Some(Action::OpenEditor);
        }

        let hovered = row_resp.hovered();
        if hovered || is_selected {
            let fill = if is_selected {
                theme::SURFACE_SECONDARY
            } else {
                Color32::from_rgb(0x18, 0x18, 0x18)
            };
            painter.rect_filled(row_rect, CornerRadius::ZERO, fill);
        }

        let row_center_y = row_rect.center().y;

        // Column 1: Abstract Thumbnail Placeholder
        let thumb_rect = Rect::from_center_size(
            Pos2::new(col_thumb_x + 18.0, row_center_y),
            Vec2::new(36.0, 24.0),
        );
        draw_abstract_thumbnail(&painter, thumb_rect, proj.editor.name());

        // Column 2: Name
        painter.text(
            Pos2::new(col_name_x, row_center_y),
            Align2::LEFT_CENTER,
            &proj.name,
            theme::font(Weight::Medium, 13.0),
            if hovered || is_selected { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY },
        );

        // Column 3: Editor Badge
        let badge_rect = Rect::from_center_size(
            Pos2::new(col_editor_x + 36.0, row_center_y),
            Vec2::new(72.0, 18.0),
        );
        painter.rect_filled(badge_rect, CornerRadius::same(4), theme::SURFACE_SECONDARY);
        painter.rect_stroke(
            badge_rect,
            CornerRadius::same(4),
            Stroke::new(1.0, theme::BORDER_PRIMARY),
            StrokeKind::Inside,
        );
        painter.text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            proj.editor.name(),
            theme::font(Weight::Medium, 10.5),
            theme::TEXT_SECONDARY,
        );

        // Column 4: Runtime
        painter.text(
            Pos2::new(col_runtime_x, row_center_y),
            Align2::LEFT_CENTER,
            &proj.duration,
            theme::font(Weight::Regular, 12.0),
            theme::TEXT_SECONDARY,
        );

        // Column 5: Modified
        painter.text(
            Pos2::new(col_modified_x, row_center_y),
            Align2::LEFT_CENTER,
            &proj.last_edited,
            theme::font(Weight::Regular, 11.5),
            theme::TEXT_MUTED,
        );

        // Divider between rows
        if i + 1 < state.recent_projects.len() {
            painter.line_segment(
                [row_rect.left_bottom(), row_rect.right_bottom()],
                Stroke::new(1.0, theme::BORDER_SECONDARY),
            );
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 7. SPLIC AGENT PANEL
// ─────────────────────────────────────────────────────────────────────────────

fn render_splic_agent_panel(ui: &mut Ui, width: f32, state: &mut DashboardState) {
    let header_h = 42.0;
    let suggested_h = 38.0 * state.suggested_actions.len() as f32 + 24.0;
    let response_h = if state.agent_last_response.is_some() { 36.0 } else { 0.0 };
    let input_h = 48.0;
    let total_h = header_h + suggested_h + response_h + input_h + 12.0;

    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::hover());
    let painter = ui.painter().clone();

    painter.rect_filled(rect, CornerRadius::same(8), theme::SURFACE_ELEVATED);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    // Panel Header: Small agent spark icon + "Splic Agent" + Green indicator + "Ready"
    let spark_center = Pos2::new(rect.left() + 20.0, rect.top() + header_h * 0.5);
    draw_sparkle(&painter, spark_center, 12.0, theme::TEXT_PRIMARY);

    painter.text(
        Pos2::new(spark_center.x + 12.0, spark_center.y),
        Align2::LEFT_CENTER,
        "Splic Agent",
        theme::font(Weight::SemiBold, 14.0),
        theme::TEXT_PRIMARY,
    );

    // Green status indicator + "Ready"
    let dot_center = Pos2::new(rect.right() - 56.0, rect.top() + header_h * 0.5);
    painter.circle_filled(dot_center, 3.5, theme::STATUS_GREEN);
    painter.text(
        Pos2::new(dot_center.x + 8.0, dot_center.y),
        Align2::LEFT_CENTER,
        "Ready",
        theme::font(Weight::Regular, 11.5),
        theme::TEXT_SECONDARY,
    );

    // Divider below header
    let div_y = rect.top() + header_h;
    painter.line_segment(
        [Pos2::new(rect.left(), div_y), Pos2::new(rect.right(), div_y)],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    // Suggested actions section
    let pad_x = 14.0;
    let mut curr_y = div_y + 12.0;

    painter.text(
        Pos2::new(rect.left() + pad_x, curr_y),
        Align2::LEFT_TOP,
        "SUGGESTED",
        theme::font(Weight::SemiBold, 10.0),
        theme::TEXT_MUTED,
    );
    curr_y += 18.0;

    let row_w = rect.width() - pad_x * 2.0;
    let mut clicked_suggestion: Option<String> = None;

    for (idx, action) in state.suggested_actions.iter().enumerate() {
        let s_rect = Rect::from_min_size(Pos2::new(rect.left() + pad_x, curr_y), Vec2::new(row_w, 32.0));
        let s_resp = ui.interact(s_rect, ui.id().with(format!("agent_sug_{idx}")), Sense::click());
        if s_resp.clicked() {
            clicked_suggestion = Some(action.text.clone());
        }

        let hovered = s_resp.hovered();
        let bg = if hovered {
            theme::SURFACE_SECONDARY
        } else {
            Color32::from_rgb(0x18, 0x18, 0x18)
        };
        painter.rect_filled(s_rect, CornerRadius::same(5), bg);
        painter.rect_stroke(
            s_rect,
            CornerRadius::same(5),
            Stroke::new(1.0, if hovered { theme::BORDER_INTERACTIVE } else { theme::BORDER_PRIMARY }),
            StrokeKind::Inside,
        );

        // Suggestion text
        painter.text(
            Pos2::new(s_rect.left() + 10.0, s_rect.center().y),
            Align2::LEFT_CENTER,
            &action.text,
            theme::font(Weight::Regular, 11.5),
            if hovered { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY },
        );

        // Category badge
        let b_w = 54.0;
        let b_h = 16.0;
        let b_rect = Rect::from_min_size(
            Pos2::new(s_rect.right() - b_w - 6.0, s_rect.center().y - b_h * 0.5),
            Vec2::new(b_w, b_h),
        );
        painter.rect_filled(b_rect, CornerRadius::same(3), theme::SURFACE_ELEVATED);
        painter.rect_stroke(
            b_rect,
            CornerRadius::same(3),
            Stroke::new(1.0, theme::BORDER_PRIMARY),
            StrokeKind::Inside,
        );
        painter.text(
            b_rect.center(),
            Align2::CENTER_CENTER,
            &action.badge,
            theme::font(Weight::Medium, 9.5),
            theme::TEXT_MUTED,
        );

        curr_y += 36.0;
    }

    if let Some(text) = clicked_suggestion {
        state.agent_input = text.clone();
        state.agent_last_response = Some(format!("Agent scheduled: '{text}'"));
    }

    // Agent response box if present
    if let Some(resp) = &state.agent_last_response {
        curr_y += 4.0;
        let resp_rect = Rect::from_min_size(Pos2::new(rect.left() + pad_x, curr_y), Vec2::new(row_w, 26.0));
        painter.rect_filled(resp_rect, CornerRadius::same(4), theme::SURFACE_SECONDARY);
        painter.circle_filled(Pos2::new(resp_rect.left() + 10.0, resp_rect.center().y), 3.0, theme::STATUS_GREEN);
        painter.text(
            Pos2::new(resp_rect.left() + 18.0, resp_rect.center().y),
            Align2::LEFT_CENTER,
            resp,
            theme::font(Weight::Regular, 11.0),
            theme::TEXT_SECONDARY,
        );
        curr_y += 32.0;
    } else {
        curr_y += 6.0;
    }

    // Bottom agent input field: "Tell the agent what to edit" + send button
    let input_container_rect = Rect::from_min_size(
        Pos2::new(rect.left() + pad_x, curr_y),
        Vec2::new(row_w, 34.0),
    );
    painter.rect_filled(input_container_rect, CornerRadius::same(6), theme::BG_MAIN);
    painter.rect_stroke(
        input_container_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    let send_btn_w = 26.0;
    let edit_w = input_container_rect.width() - send_btn_w - 16.0;
    let edit_rect = Rect::from_min_size(
        Pos2::new(input_container_rect.left() + 8.0, input_container_rect.top()),
        Vec2::new(edit_w, input_container_rect.height()),
    );

    let mut edit_child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(edit_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let edit_resp = edit_child.add(
        egui::TextEdit::singleline(&mut state.agent_input)
            .hint_text("Tell the agent what to edit")
            .frame(egui::Frame::NONE)
            .font(theme::font(Weight::Regular, 12.0))
            .text_color(theme::TEXT_PRIMARY)
            .desired_width(edit_w),
    );

    let send_rect = Rect::from_center_size(
        Pos2::new(input_container_rect.right() - send_btn_w * 0.5 - 4.0, input_container_rect.center().y),
        Vec2::splat(send_btn_w),
    );
    let send_resp = ui.interact(send_rect, ui.id().with("agent_send_btn"), Sense::click());
    let send_hover = send_resp.hovered();

    painter.rect_filled(
        send_rect,
        CornerRadius::same(4),
        if send_hover { Color32::from_rgb(0xE5, 0xE5, 0xE5) } else { theme::BTN_PRIMARY },
    );
    draw_arrow_up(&painter, send_rect.center(), 10.0, theme::BTN_PRIMARY_TEXT);

    if (send_resp.clicked() || (edit_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))))
        && !state.agent_input.trim().is_empty()
    {
        state.agent_last_response = Some(format!("Agent analyzing: '{}'", state.agent_input.trim()));
        state.agent_input.clear();
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 8. YOUR PLUGINS PANEL
// ─────────────────────────────────────────────────────────────────────────────

fn render_your_plugins_panel(ui: &mut Ui, width: f32, state: &mut DashboardState) {
    let header_h = 42.0;
    let row_h = 48.0;
    let total_h = header_h + row_h * state.plugins.len() as f32 + 6.0;

    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::hover());
    let painter = ui.painter().clone();

    painter.rect_filled(rect, CornerRadius::same(8), theme::SURFACE_ELEVATED);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    // Panel Header: "Your plugins" on left, "Manage" button on right
    let title_pos = Pos2::new(rect.left() + 16.0, rect.top() + header_h * 0.5);
    painter.text(
        title_pos,
        Align2::LEFT_CENTER,
        "Your plugins",
        theme::font(Weight::SemiBold, 14.0),
        theme::TEXT_PRIMARY,
    );

    // Manage button
    let manage_rect = Rect::from_min_size(
        Pos2::new(rect.right() - 68.0, rect.top() + 8.0),
        Vec2::new(54.0, 24.0),
    );
    let manage_resp = ui.interact(manage_rect, ui.id().with("manage_plugins_btn"), Sense::click());
    if manage_resp.clicked() {
        state.active_tab = DashboardTab::Plugins;
    }
    let manage_hover = manage_resp.hovered();
    painter.text(
        manage_rect.center(),
        Align2::CENTER_CENTER,
        "Manage",
        theme::font(Weight::Medium, 12.0),
        if manage_hover { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY },
    );

    // Divider below header
    let div_y = rect.top() + header_h;
    painter.line_segment(
        [Pos2::new(rect.left(), div_y), Pos2::new(rect.right(), div_y)],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    let pad_x = 16.0;

    // Plugin rows
    for (i, plugin) in state.plugins.iter_mut().enumerate() {
        let row_top = div_y + i as f32 * row_h;
        let row_rect = Rect::from_min_size(Pos2::new(rect.left(), row_top), Vec2::new(rect.width(), row_h));
        let row_center_y = row_rect.center().y;

        // Plugin Name & Description
        painter.text(
            Pos2::new(row_rect.left() + pad_x, row_top + 8.0),
            Align2::LEFT_TOP,
            &plugin.name,
            theme::font(Weight::Medium, 13.0),
            theme::TEXT_PRIMARY,
        );

        painter.text(
            Pos2::new(row_rect.left() + pad_x, row_top + 25.0),
            Align2::LEFT_TOP,
            &plugin.description,
            theme::font(Weight::Regular, 11.0),
            theme::TEXT_MUTED,
        );

        // Right side: Status indicator + Toggle switch
        let toggle_w = 32.0;
        let toggle_h = 18.0;
        let toggle_rect = Rect::from_min_size(
            Pos2::new(row_rect.right() - pad_x - toggle_w, row_center_y - toggle_h * 0.5),
            Vec2::new(toggle_w, toggle_h),
        );

        let mut toggle_child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(toggle_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        monochrome_toggle(&mut toggle_child, &mut plugin.enabled);

        // Status text with dot (to the left of toggle)
        let (status_text, dot_color, text_color) = if plugin.enabled {
            ("Active", theme::STATUS_GREEN, theme::TEXT_SECONDARY)
        } else {
            ("Inactive", theme::TEXT_MUTED, theme::TEXT_MUTED)
        };

        let status_font = theme::font(Weight::Regular, 11.0);
        let status_w = components::measure(ui, status_text, &status_font, text_color);
        let dot_x = toggle_rect.left() - 14.0 - status_w - 6.0;
        painter.circle_filled(Pos2::new(dot_x, row_center_y), 3.0, dot_color);
        painter.text(
            Pos2::new(dot_x + 6.0, row_center_y),
            Align2::LEFT_CENTER,
            status_text,
            status_font,
            text_color,
        );

        // Divider between rows
        if i + 1 < 3 {
            painter.line_segment(
                [
                    Pos2::new(rect.left() + pad_x, row_rect.bottom()),
                    Pos2::new(rect.right() - pad_x, row_rect.bottom()),
                ],
                Stroke::new(1.0, theme::BORDER_SECONDARY),
            );
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 9. BOTTOM STATUS BAR
// ─────────────────────────────────────────────────────────────────────────────

fn render_status_bar(ui: &mut Ui, rect: Rect, state: &DashboardState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_SIDEBAR);
    painter.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    let center_y = rect.center().y;
    let pad_x = 18.0;
    let mono_font = theme::font(Weight::Regular, 11.0);

    // Left side: installed count · update count
    let installed = state.plugins_page.installed_count();
    let updates = state.plugins_page.update_count();
    let status_left = if updates > 0 {
        format!("{installed} installed  ·  {updates} update")
    } else {
        format!("{installed} installed")
    };

    let dot_center = Pos2::new(rect.left() + pad_x, center_y);
    painter.circle_filled(dot_center, 3.0, theme::STATUS_GREEN);

    let mut cursor_x = dot_center.x + 8.0;
    painter.text(
        Pos2::new(cursor_x, center_y),
        Align2::LEFT_CENTER,
        &status_left,
        mono_font.clone(),
        theme::TEXT_SECONDARY,
    );
    cursor_x += components::measure(ui, &status_left, &mono_font, theme::TEXT_SECONDARY) + 10.0;

    painter.text(
        Pos2::new(cursor_x, center_y),
        Align2::LEFT_CENTER,
        "•",
        mono_font.clone(),
        Color32::from_rgb(0x40, 0x40, 0x40),
    );
    cursor_x += 10.0;

    painter.text(
        Pos2::new(cursor_x, center_y),
        Align2::LEFT_CENTER,
        "Plugins folder synced",
        mono_font.clone(),
        theme::TEXT_MUTED,
    );

    // Right side: GPU acceleration on • Proxy cache 1.2 GB • Version v1.0.0
    let mut right_x = rect.right() - pad_x;

    let v_str = "v1.0.0";
    let v_w = components::measure(ui, v_str, &mono_font, theme::TEXT_MUTED);
    painter.text(
        Pos2::new(right_x, center_y),
        Align2::RIGHT_CENTER,
        v_str,
        mono_font.clone(),
        theme::TEXT_MUTED,
    );
    right_x -= v_w + 10.0;

    painter.text(
        Pos2::new(right_x, center_y),
        Align2::RIGHT_CENTER,
        "•",
        mono_font.clone(),
        Color32::from_rgb(0x40, 0x40, 0x40),
    );
    right_x -= 10.0;

    let cache_str = "Proxy cache 1.2 GB";
    let cache_w = components::measure(ui, cache_str, &mono_font, theme::TEXT_MUTED);
    painter.text(
        Pos2::new(right_x, center_y),
        Align2::RIGHT_CENTER,
        cache_str,
        mono_font.clone(),
        theme::TEXT_MUTED,
    );
    right_x -= cache_w + 10.0;

    painter.text(
        Pos2::new(right_x, center_y),
        Align2::RIGHT_CENTER,
        "•",
        mono_font.clone(),
        Color32::from_rgb(0x40, 0x40, 0x40),
    );
    right_x -= 10.0;

    let gpu_str = "GPU acceleration on";
    painter.text(
        Pos2::new(right_x, center_y),
        Align2::RIGHT_CENTER,
        gpu_str,
        mono_font,
        theme::TEXT_MUTED,
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// VIEW SCREENS FOR NON-DASHBOARD TABS (Projects, Plugins, Cloud, Settings)
// ─────────────────────────────────────────────────────────────────────────────

fn render_projects_view(ui: &mut Ui, rect: Rect, state: &mut DashboardState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_MAIN);

    let inner = rect.shrink2(Vec2::new(28.0, 24.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    child.horizontal(|h| {
        h.label(
            egui::RichText::new("WORKSPACE / ")
                .font(theme::font(Weight::SemiBold, 11.0))
                .color(theme::TEXT_MUTED),
        );
        h.label(
            egui::RichText::new("Projects")
                .font(theme::font(Weight::SemiBold, 11.0))
                .color(theme::TEXT_SECONDARY),
        );
    });
    child.add_space(4.0);

    child.horizontal(|h| {
        h.label(
            egui::RichText::new("All Projects")
                .font(theme::font(Weight::SemiBold, 22.0))
                .color(theme::TEXT_PRIMARY),
        );
        h.with_layout(Layout::right_to_left(Align::Center), |r| {
            if monochrome_primary_button(r, "New Project", 32.0, true).clicked() {
                state.show_new_project_modal = true;
            }
            r.add_space(8.0);
            if monochrome_secondary_button(r, "← Back to Dashboard", 32.0).clicked() {
                state.active_tab = DashboardTab::Dashboard;
            }
        });
    });

    child.add_space(18.0);

    // List of all projects
    let card_w = (child.available_width() - 16.0) / 2.0;
    child.horizontal_wrapped(|wrap_ui| {
        for proj in &state.recent_projects {
            let (p_rect, resp) = wrap_ui.allocate_exact_size(Vec2::new(card_w, 90.0), Sense::click());
            let hovered = resp.hovered();
            let is_sel = state.selected_project_id.as_deref() == Some(&proj.id);
            let p_painter = wrap_ui.painter();

            let fill = if is_sel {
                theme::SURFACE_SECONDARY
            } else if hovered {
                Color32::from_rgb(0x18, 0x18, 0x18)
            } else {
                theme::SURFACE_ELEVATED
            };
            p_painter.rect_filled(p_rect, CornerRadius::same(6), fill);
            p_painter.rect_stroke(
                p_rect,
                CornerRadius::same(6),
                Stroke::new(1.0, if is_sel { theme::BORDER_INTERACTIVE } else { theme::BORDER_PRIMARY }),
                StrokeKind::Inside,
            );

            // Thumbnail
            let th_rect = Rect::from_min_size(
                Pos2::new(p_rect.left() + 14.0, p_rect.top() + 16.0),
                Vec2::new(56.0, 38.0),
            );
            draw_abstract_thumbnail(&p_painter, th_rect, proj.editor.name());

            // Details
            let text_left = th_rect.right() + 14.0;
            p_painter.text(
                Pos2::new(text_left, p_rect.top() + 16.0),
                Align2::LEFT_TOP,
                &proj.name,
                theme::font(Weight::SemiBold, 14.0),
                theme::TEXT_PRIMARY,
            );
            p_painter.text(
                Pos2::new(text_left, p_rect.top() + 38.0),
                Align2::LEFT_TOP,
                format!("{} • Runtime {} • Edited {}", proj.editor.name(), proj.duration, proj.last_edited),
                theme::font(Weight::Regular, 11.5),
                theme::TEXT_SECONDARY,
            );

            if resp.clicked() {
                state.selected_project_id = Some(proj.id.clone());
            }
        }
    });
}

fn render_plugins_view(ui: &mut Ui, rect: Rect, state: &mut DashboardState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_MAIN);

    let inner = rect.shrink2(Vec2::new(28.0, 24.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    child.horizontal(|h| {
        h.label(
            egui::RichText::new("WORKSPACE / ")
                .font(theme::font(Weight::SemiBold, 11.0))
                .color(theme::TEXT_MUTED),
        );
        h.label(
            egui::RichText::new("Plugins")
                .font(theme::font(Weight::SemiBold, 11.0))
                .color(theme::TEXT_SECONDARY),
        );
    });
    child.add_space(4.0);

    child.horizontal(|h| {
        h.label(
            egui::RichText::new("Installed Plugins")
                .font(theme::font(Weight::SemiBold, 22.0))
                .color(theme::TEXT_PRIMARY),
        );
        h.with_layout(Layout::right_to_left(Align::Center), |r| {
            if monochrome_secondary_button(r, "← Back to Dashboard", 32.0).clicked() {
                state.active_tab = DashboardTab::Dashboard;
            }
        });
    });

    child.add_space(18.0);

    for plugin in &mut state.plugins {
        let card_w = child.available_width();
        let (p_rect, _) = child.allocate_exact_size(Vec2::new(card_w, 72.0), Sense::hover());
        let p_painter = child.painter().clone();

        p_painter.rect_filled(p_rect, CornerRadius::same(6), theme::SURFACE_ELEVATED);
        p_painter.rect_stroke(
            p_rect,
            CornerRadius::same(6),
            Stroke::new(1.0, theme::BORDER_PRIMARY),
            StrokeKind::Inside,
        );

        p_painter.text(
            Pos2::new(p_rect.left() + 16.0, p_rect.top() + 16.0),
            Align2::LEFT_TOP,
            &plugin.name,
            theme::font(Weight::SemiBold, 14.5),
            theme::TEXT_PRIMARY,
        );

        p_painter.text(
            Pos2::new(p_rect.left() + 16.0, p_rect.top() + 38.0),
            Align2::LEFT_TOP,
            format!("Category: {}  •  Version: {}", plugin.category, plugin.version),
            theme::font(Weight::Regular, 11.5),
            theme::TEXT_SECONDARY,
        );

        let toggle_rect = Rect::from_center_size(
            Pos2::new(p_rect.right() - 32.0, p_rect.center().y),
            Vec2::new(32.0, 18.0),
        );
        let mut t_child = child.new_child(
            egui::UiBuilder::new()
                .max_rect(toggle_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        monochrome_toggle(&mut t_child, &mut plugin.enabled);

        let (st, sc) = if plugin.enabled {
            ("Active", theme::STATUS_GREEN)
        } else {
            ("Inactive", theme::TEXT_MUTED)
        };
        p_painter.circle_filled(Pos2::new(toggle_rect.left() - 60.0, p_rect.center().y), 3.0, sc);
        p_painter.text(
            Pos2::new(toggle_rect.left() - 52.0, p_rect.center().y),
            Align2::LEFT_CENTER,
            st,
            theme::font(Weight::Regular, 11.5),
            theme::TEXT_SECONDARY,
        );

        child.add_space(8.0);
    }
}

fn render_cloud_library_view(ui: &mut Ui, rect: Rect, state: &mut DashboardState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_MAIN);

    let inner = rect.shrink2(Vec2::new(28.0, 24.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    child.horizontal(|h| {
        h.label(
            egui::RichText::new("WORKSPACE / ")
                .font(theme::font(Weight::SemiBold, 11.0))
                .color(theme::TEXT_MUTED),
        );
        h.label(
            egui::RichText::new("Cloud Library")
                .font(theme::font(Weight::SemiBold, 11.0))
                .color(theme::TEXT_SECONDARY),
        );
    });
    child.add_space(4.0);

    child.horizontal(|h| {
        h.label(
            egui::RichText::new("Cloud Storage & Media")
                .font(theme::font(Weight::SemiBold, 22.0))
                .color(theme::TEXT_PRIMARY),
        );
        h.with_layout(Layout::right_to_left(Align::Center), |r| {
            if monochrome_secondary_button(r, "← Back to Dashboard", 32.0).clicked() {
                state.active_tab = DashboardTab::Dashboard;
            }
        });
    });

    child.add_space(18.0);

    let (c_rect, _) = child.allocate_exact_size(Vec2::new(child.available_width(), 100.0), Sense::hover());
    let c_painter = child.painter().clone();
    c_painter.rect_filled(c_rect, CornerRadius::same(6), theme::SURFACE_ELEVATED);
    c_painter.rect_stroke(
        c_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    c_painter.text(
        Pos2::new(c_rect.left() + 20.0, c_rect.top() + 18.0),
        Align2::LEFT_TOP,
        "Storage Quota (2.4 GB of 10 GB used)",
        theme::font(Weight::SemiBold, 14.0),
        theme::TEXT_PRIMARY,
    );

    let bar_rect = Rect::from_min_size(
        Pos2::new(c_rect.left() + 20.0, c_rect.top() + 48.0),
        Vec2::new(c_rect.width() - 40.0, 8.0),
    );
    c_painter.rect_filled(bar_rect, CornerRadius::same(4), theme::SURFACE_SECONDARY);
    let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(bar_rect.width() * 0.24, 8.0));
    c_painter.rect_filled(fill_rect, CornerRadius::same(4), theme::TEXT_PRIMARY);

    c_painter.text(
        Pos2::new(c_rect.left() + 20.0, c_rect.top() + 68.0),
        Align2::LEFT_TOP,
        "All media assets and proxies automatically synchronized with Splic Cloud",
        theme::font(Weight::Regular, 11.5),
        theme::TEXT_MUTED,
    );
}

fn render_settings_view(ui: &mut Ui, rect: Rect, state: &mut DashboardState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_MAIN);

    let inner = rect.shrink2(Vec2::new(28.0, 24.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    child.horizontal(|h| {
        h.label(
            egui::RichText::new("WORKSPACE / ")
                .font(theme::font(Weight::SemiBold, 11.0))
                .color(theme::TEXT_MUTED),
        );
        h.label(
            egui::RichText::new("Settings")
                .font(theme::font(Weight::SemiBold, 11.0))
                .color(theme::TEXT_SECONDARY),
        );
    });
    child.add_space(4.0);

    child.horizontal(|h| {
        h.label(
            egui::RichText::new("Preferences")
                .font(theme::font(Weight::SemiBold, 22.0))
                .color(theme::TEXT_PRIMARY),
        );
        h.with_layout(Layout::right_to_left(Align::Center), |r| {
            if monochrome_secondary_button(r, "← Back to Dashboard", 32.0).clicked() {
                state.active_tab = DashboardTab::Dashboard;
            }
        });
    });

    child.add_space(18.0);

    let settings = [
        ("Hardware Acceleration", "GPU rendering and decoding enabled for real-time playback", "Enabled"),
        ("Proxy Cache", "Maximum local disk cache allocated for intermediate timeline proxies", "1.2 / 50 GB"),
        ("Theme Appearance", "Sophisticated black-and-white monochrome design", "Monochrome Dark"),
        ("Application Version", "Splic Creative Studio Desktop Client", "v1.0.0"),
    ];

    for (title, desc, status) in settings {
        let (s_rect, _) = child.allocate_exact_size(Vec2::new(child.available_width(), 64.0), Sense::hover());
        let s_painter = child.painter().clone();
        s_painter.rect_filled(s_rect, CornerRadius::same(6), theme::SURFACE_ELEVATED);
        s_painter.rect_stroke(
            s_rect,
            CornerRadius::same(6),
            Stroke::new(1.0, theme::BORDER_PRIMARY),
            StrokeKind::Inside,
        );

        s_painter.text(
            Pos2::new(s_rect.left() + 16.0, s_rect.top() + 14.0),
            Align2::LEFT_TOP,
            title,
            theme::font(Weight::SemiBold, 13.5),
            theme::TEXT_PRIMARY,
        );

        s_painter.text(
            Pos2::new(s_rect.left() + 16.0, s_rect.top() + 34.0),
            Align2::LEFT_TOP,
            desc,
            theme::font(Weight::Regular, 11.5),
            theme::TEXT_MUTED,
        );

        s_painter.text(
            Pos2::new(s_rect.right() - 16.0, s_rect.center().y),
            Align2::RIGHT_CENTER,
            status,
            theme::font(Weight::Medium, 12.0),
            theme::TEXT_SECONDARY,
        );

        child.add_space(8.0);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. MODALS & POPUPS
// ─────────────────────────────────────────────────────────────────────────────

fn render_profile_menu(
    ui: &mut Ui,
    bounds: Rect,
    state: &mut DashboardState,
    action: &mut Option<Action>,
) {
    let backdrop = ui.interact(bounds, ui.id().with("profile_backdrop"), Sense::click());
    if backdrop.clicked() {
        state.show_profile_menu = false;
        return;
    }

    let menu_w = 200.0;
    let menu_h = 138.0;
    let menu_rect = Rect::from_min_size(
        Pos2::new(bounds.right() - menu_w - 18.0, bounds.top() + 48.0 + 4.0),
        Vec2::new(menu_w, menu_h),
    );

    let painter = ui.painter().clone();
    painter.rect_filled(menu_rect, CornerRadius::same(8), theme::SURFACE_ELEVATED);
    painter.rect_stroke(
        menu_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    // Profile summary
    painter.text(
        Pos2::new(menu_rect.left() + 14.0, menu_rect.top() + 14.0),
        Align2::LEFT_TOP,
        "Creator Account",
        theme::font(Weight::SemiBold, 13.0),
        theme::TEXT_PRIMARY,
    );
    painter.text(
        Pos2::new(menu_rect.left() + 14.0, menu_rect.top() + 30.0),
        Align2::LEFT_TOP,
        "creator@splic.co",
        theme::font(Weight::Regular, 11.0),
        theme::TEXT_MUTED,
    );

    // Divider
    painter.line_segment(
        [
            Pos2::new(menu_rect.left(), menu_rect.top() + 50.0),
            Pos2::new(menu_rect.right(), menu_rect.top() + 50.0),
        ],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    // Settings item
    let set_rect = Rect::from_min_size(
        Pos2::new(menu_rect.left() + 4.0, menu_rect.top() + 56.0),
        Vec2::new(menu_w - 8.0, 32.0),
    );
    let set_resp = ui.interact(set_rect, ui.id().with("profile_settings_opt"), Sense::click());
    if set_resp.hovered() {
        painter.rect_filled(set_rect, CornerRadius::same(4), theme::SURFACE_SECONDARY);
    }
    painter.text(
        Pos2::new(set_rect.left() + 10.0, set_rect.center().y),
        Align2::LEFT_CENTER,
        "Settings",
        theme::font(Weight::Regular, 12.0),
        theme::TEXT_PRIMARY,
    );
    if set_resp.clicked() {
        state.previous_tab = state.active_tab;
        state.active_tab = DashboardTab::Profile;
        state.profile_page.account_nav = super::profile_screen::AccountNav::Settings;
        state.profile_page.settings_nav = super::profile_screen::SettingsNav::General;
        state.show_profile_menu = false;
    }

    // Sign out item
    let so_rect = Rect::from_min_size(
        Pos2::new(menu_rect.left() + 4.0, menu_rect.top() + 92.0),
        Vec2::new(menu_w - 8.0, 32.0),
    );
    let so_resp = ui.interact(so_rect, ui.id().with("profile_signout_opt"), Sense::click());
    if so_resp.hovered() {
        painter.rect_filled(so_rect, CornerRadius::same(4), theme::SURFACE_SECONDARY);
    }
    painter.text(
        Pos2::new(so_rect.left() + 10.0, so_rect.center().y),
        Align2::LEFT_CENTER,
        "Sign Out",
        theme::font(Weight::Regular, 12.0),
        theme::TEXT_PRIMARY,
    );
    if so_resp.clicked() {
        state.show_profile_menu = false;
        *action = Some(Action::SignOut);
    }
}

fn render_new_project_modal(ui: &mut Ui, bounds: Rect, state: &mut DashboardState) {
    let painter = ui.painter().clone();
    // Modal backdrop
    painter.rect_filled(bounds, CornerRadius::ZERO, Color32::from_black_alpha(180));

    let modal_w = 460.0_f32.min(bounds.width() - 32.0);
    let modal_h = 360.0;
    let modal_rect = Rect::from_center_size(bounds.center(), Vec2::new(modal_w, modal_h));

    painter.rect_filled(modal_rect, CornerRadius::same(10), theme::SURFACE_ELEVATED);
    painter.rect_stroke(
        modal_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    let inner = modal_rect.shrink2(Vec2::new(24.0, 22.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    child.label(
        egui::RichText::new("New Project")
            .font(theme::font(Weight::SemiBold, 18.0))
            .color(theme::TEXT_PRIMARY),
    );
    child.add_space(2.0);
    child.label(
        egui::RichText::new("Choose an editor and set a project name.")
            .font(theme::font(Weight::Regular, 12.0))
            .color(theme::TEXT_SECONDARY),
    );
    child.add_space(14.0);

    // Name field
    child.label(
        egui::RichText::new("PROJECT NAME")
            .font(theme::font(Weight::SemiBold, 10.0))
            .color(theme::TEXT_MUTED),
    );
    child.add_space(4.0);
    egui::Frame::NONE
        .fill(theme::BG_MAIN)
        .stroke(Stroke::new(1.0, theme::BORDER_PRIMARY))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(&mut child, |f_ui| {
            f_ui.add(
                egui::TextEdit::singleline(&mut state.new_project_name)
                    .frame(egui::Frame::NONE)
                    .font(theme::font(Weight::Medium, 13.0))
                    .text_color(theme::TEXT_PRIMARY)
                    .desired_width(f_ui.available_width()),
            );
        });

    child.add_space(14.0);

    // Editor choice
    child.label(
        egui::RichText::new("EDITOR KIND")
            .font(theme::font(Weight::SemiBold, 10.0))
            .color(theme::TEXT_MUTED),
    );
    child.add_space(6.0);

    let editors = [
        (EditorKind::FilmCraft, "FilmCraft (Video Editing)"),
        (EditorKind::EffectCraft, "EffectCraft (Visual Effects)"),
        (EditorKind::LightCraft, "LightCraft (Color Grading)"),
    ];

    for (kind, label) in editors {
        let is_sel = state.new_project_editor == kind;
        let (e_rect, e_resp) = child.allocate_exact_size(Vec2::new(child.available_width(), 30.0), Sense::click());
        let e_painter = child.painter().clone();

        let fill = if is_sel {
            theme::SURFACE_SECONDARY
        } else if e_resp.hovered() {
            Color32::from_rgb(0x18, 0x18, 0x18)
        } else {
            theme::BG_MAIN
        };
        e_painter.rect_filled(e_rect, CornerRadius::same(5), fill);
        e_painter.rect_stroke(
            e_rect,
            CornerRadius::same(5),
            Stroke::new(1.0, if is_sel { theme::BORDER_INTERACTIVE } else { theme::BORDER_PRIMARY }),
            StrokeKind::Inside,
        );

        e_painter.text(
            Pos2::new(e_rect.left() + 10.0, e_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::font(Weight::Medium, 12.0),
            if is_sel { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY },
        );

        if is_sel {
            e_painter.circle_filled(Pos2::new(e_rect.right() - 14.0, e_rect.center().y), 3.5, theme::TEXT_PRIMARY);
        }

        if e_resp.clicked() {
            state.new_project_editor = kind;
        }

        child.add_space(4.0);
    }

    child.add_space(14.0);

    // Modal buttons
    child.with_layout(Layout::right_to_left(Align::Center), |r| {
        if monochrome_primary_button(r, "Create Project", 32.0, false).clicked() {
            let new_proj = RecentProject {
                id: format!("proj_{}", state.recent_projects.len() + 1),
                name: state.new_project_name.clone(),
                duration: "00:00".into(),
                last_edited: "Just now".into(),
                editor: state.new_project_editor,
            };
            state.selected_project_id = Some(new_proj.id.clone());
            state.recent_projects.insert(0, new_proj);
            state.show_new_project_modal = false;
        }
        r.add_space(8.0);
        if monochrome_secondary_button(r, "Cancel", 32.0).clicked() {
            state.show_new_project_modal = false;
        }
    });
}

fn render_feedback_modal(ui: &mut Ui, bounds: Rect, state: &mut DashboardState) {
    let painter = ui.painter().clone();
    painter.rect_filled(bounds, CornerRadius::ZERO, Color32::from_black_alpha(180));

    let modal_w = 420.0_f32.min(bounds.width() - 32.0);
    let modal_h = 280.0;
    let modal_rect = Rect::from_center_size(bounds.center(), Vec2::new(modal_w, modal_h));

    painter.rect_filled(modal_rect, CornerRadius::same(10), theme::SURFACE_ELEVATED);
    painter.rect_stroke(
        modal_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, theme::BORDER_PRIMARY),
        StrokeKind::Inside,
    );

    let inner = modal_rect.shrink2(Vec2::new(22.0, 20.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    child.label(
        egui::RichText::new("Suggest a feature")
            .font(theme::font(Weight::SemiBold, 17.0))
            .color(theme::TEXT_PRIMARY),
    );
    child.add_space(2.0);
    child.label(
        egui::RichText::new("Tell us what tools or workflows you'd like in Splic.")
            .font(theme::font(Weight::Regular, 12.0))
            .color(theme::TEXT_SECONDARY),
    );
    child.add_space(12.0);

    if state.feedback_submitted {
        child.add_space(20.0);
        child.vertical_centered(|c| {
            c.label(
                egui::RichText::new("Thank you for your feedback!")
                    .font(theme::font(Weight::SemiBold, 14.0))
                    .color(theme::STATUS_GREEN),
            );
            c.add_space(6.0);
            c.label(
                egui::RichText::new("Your suggestion has been logged.")
                    .font(theme::font(Weight::Regular, 12.0))
                    .color(theme::TEXT_SECONDARY),
            );
            c.add_space(20.0);
            if monochrome_secondary_button(c, "Close", 30.0).clicked() {
                state.show_feedback_modal = false;
                state.feedback_submitted = false;
                state.feedback_text.clear();
            }
        });
    } else {
        egui::Frame::NONE
            .fill(theme::BG_MAIN)
            .stroke(Stroke::new(1.0, theme::BORDER_PRIMARY))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(&mut child, |f_ui| {
                f_ui.add(
                    egui::TextEdit::multiline(&mut state.feedback_text)
                        .hint_text("Describe your suggestion or feature idea...")
                        .frame(egui::Frame::NONE)
                        .desired_rows(4)
                        .font(theme::font(Weight::Regular, 12.5))
                        .text_color(theme::TEXT_PRIMARY)
                        .desired_width(f_ui.available_width()),
                );
            });

        child.add_space(14.0);

        child.with_layout(Layout::right_to_left(Align::Center), |r| {
            if monochrome_primary_button(r, "Submit", 32.0, false).clicked() {
                if !state.feedback_text.trim().is_empty() {
                    state.feedback_submitted = true;
                }
            }
            r.add_space(8.0);
            if monochrome_secondary_button(r, "Cancel", 32.0).clicked() {
                state.show_feedback_modal = false;
            }
        });
    }
}
