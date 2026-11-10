//! Splic Desktop Dashboard screen.
//!
//! Implements the main dashboard conforming to the Splic Midnight design system:
//! - Top navigation bar (Plugins, Cloud Library, Context branding, Settings, Profile)
//! - Left sidebar (New Project, Recent Projects list, Feedback trigger)
//! - Main content area (Welcome empty state, Recent Project cards, Your Plugins)
//! - Selected project staging view (prepares for future editor integration)
//! - New Project modal (name entry, editor choice: FilmCraft / EffectCraft / LightCraft)
//! - Clean placeholder screens for Plugins, Cloud Library, Settings, and Profile menu.

use egui::{
    Align, Align2, Color32, CornerRadius, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use super::components::{
    self, accent_primary_button, refined_nav_button, refined_secondary_button, splic_logo_badge,
};
use super::Action;
use crate::theme::{self, BrandAssets, Weight};

/// Navigation tabs accessible from the top bar or section shortcuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DashboardTab {
    Projects,
    Plugins,
    CloudLibrary,
    Settings,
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

    pub(crate) fn role(&self) -> &'static str {
        match self {
            Self::FilmCraft => "Video editing",
            Self::EffectCraft => "Visual effects and motion graphics",
            Self::LightCraft => "Colour grading and finishing",
        }
    }

    /// Small colored square tint for sidebar and cards.
    fn accent_color(&self) -> Color32 {
        match self {
            Self::FilmCraft => Color32::from_rgb(0x3A, 0x6B, 0xE0),
            Self::EffectCraft => Color32::from_rgb(0x7B, 0x4A, 0xE0),
            Self::LightCraft => Color32::from_rgb(0x2A, 0x9E, 0x78),
        }
    }

    /// Thumbnail gradient start color.
    fn grad_a(&self) -> Color32 {
        match self {
            Self::FilmCraft => theme::FILMCRAFT_GRAD_A,
            Self::EffectCraft => theme::EFFECTCRAFT_GRAD_A,
            Self::LightCraft => theme::LIGHTCRAFT_GRAD_A,
        }
    }

    /// Thumbnail gradient end color.
    fn grad_b(&self) -> Color32 {
        match self {
            Self::FilmCraft => theme::FILMCRAFT_GRAD_B,
            Self::EffectCraft => theme::EFFECTCRAFT_GRAD_B,
            Self::LightCraft => theme::LIGHTCRAFT_GRAD_B,
        }
    }
}

/// A recent creative project in the user's workspace.
#[derive(Debug, Clone)]
pub(crate) struct RecentProject {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) duration: Option<String>,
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

/// In-memory state for the dashboard and its interactive modals.
pub(crate) struct DashboardState {
    pub(crate) active_tab: DashboardTab,
    pub(crate) selected_project_id: Option<String>,
    pub(crate) recent_projects: Vec<RecentProject>,
    pub(crate) plugins: Vec<PluginItem>,
    pub(crate) show_new_project_modal: bool,
    pub(crate) show_profile_menu: bool,
    pub(crate) show_feedback_modal: bool,
    pub(crate) feedback_submitted: bool,
    pub(crate) feedback_text: String,
    // New project modal form fields
    pub(crate) new_project_name: String,
    pub(crate) new_project_editor: EditorKind,
}

impl Default for DashboardState {
    fn default() -> Self {
        Self {
            active_tab: DashboardTab::Projects,
            selected_project_id: None,
            recent_projects: vec![
                RecentProject {
                    id: "proj_podcast_42".into(),
                    name: "Podcast Ep 42".into(),
                    duration: Some("45:10".into()),
                    last_edited: "Edited 2h ago".into(),
                    editor: EditorKind::FilmCraft,
                },
                RecentProject {
                    id: "proj_gaming_montage".into(),
                    name: "Gaming Montage".into(),
                    duration: Some("04:18".into()),
                    last_edited: "Edited yesterday".into(),
                    editor: EditorKind::EffectCraft,
                },
                RecentProject {
                    id: "proj_cinematic_trailer".into(),
                    name: "Cinematic Trailer".into(),
                    duration: Some("02:30".into()),
                    last_edited: "Edited 3 days ago".into(),
                    editor: EditorKind::LightCraft,
                },
                RecentProject {
                    id: "proj_interview_cut".into(),
                    name: "Interview Cut".into(),
                    duration: Some("18:05".into()),
                    last_edited: "Edited 1 week ago".into(),
                    editor: EditorKind::FilmCraft,
                },
            ],
            plugins: vec![
                PluginItem {
                    name: "Gaming".into(),
                    category: "Capture & Markers".into(),
                    description: "High-framerate clip markers and auto-highlights for stream capture".into(),
                    enabled: true,
                    version: "v1.2.0".into(),
                },
                PluginItem {
                    name: "Podcast".into(),
                    category: "Audio & Speech".into(),
                    description: "Multi-track voice leveling, silence detection, and chapter marks".into(),
                    enabled: true,
                    version: "v2.0.4".into(),
                },
                PluginItem {
                    name: "Cinematic".into(),
                    category: "Colour & Finish".into(),
                    description: "Film grain simulation, ACES color transforms, and anamorphic flares".into(),
                    enabled: false,
                    version: "v0.9.1".into(),
                },
            ],
            show_new_project_modal: false,
            show_profile_menu: false,
            show_feedback_modal: false,
            feedback_submitted: false,
            feedback_text: String::new(),
            new_project_name: "Untitled Project".into(),
            new_project_editor: EditorKind::FilmCraft,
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

        // 1. Top Navigation Bar (48px fixed height)
        let top_bar_rect = Rect::from_min_size(bounds.min, Vec2::new(bounds.width(), 48.0));
        render_top_bar(ui, assets, top_bar_rect, state, &mut action);

        // 2. Lower Area: Left Sidebar + Central Content
        let lower_bounds = Rect::from_min_max(
            Pos2::new(bounds.left(), bounds.top() + 48.0),
            bounds.max,
        );

        let sidebar_width = 240.0_f32.min(lower_bounds.width() * 0.3).max(200.0);
        let sidebar_rect = Rect::from_min_size(
            lower_bounds.min,
            Vec2::new(sidebar_width, lower_bounds.height()),
        );

        let content_rect = Rect::from_min_max(
            Pos2::new(lower_bounds.left() + sidebar_width, lower_bounds.top()),
            lower_bounds.max,
        );

        // Render Left Sidebar
        render_sidebar(ui, sidebar_rect, state);

        // Render Main Content
        render_main_content(ui, assets, content_rect, state, &mut action);

        // 3. Modals and Dropdowns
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
// TOP NAVIGATION BAR
// ─────────────────────────────────────────────────────────────────────────────

fn render_top_bar(
    ui: &mut Ui,
    assets: &BrandAssets,
    rect: Rect,
    state: &mut DashboardState,
    _action: &mut Option<Action>,
) {
    let painter = ui.painter();
    // Surface background
    painter.rect_filled(rect, CornerRadius::ZERO, theme::SURFACE);
    // Subtle bottom divider
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, theme::BORDER_SUBTLE),
    );

    let mut bar_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(16.0, 6.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );

    // Left Section: Logo mark + "Splic" wordmark
    let mark_h = 18.0;
    let mark_w = (mark_h * components::SPLIC_LOGO_ASPECT).round();
    let (mark_rect, _) = bar_ui.allocate_exact_size(Vec2::new(mark_w, mark_h), Sense::hover());
    bar_ui.painter().image(
        assets.logo.id(),
        mark_rect,
        components::SPLIC_LOGO_UV,
        Color32::WHITE,
    );
    bar_ui.add_space(6.0);
    bar_ui.label(
        egui::RichText::new("Splic")
            .font(theme::font(Weight::SemiBold, 14.0))
            .color(theme::TEXT_PRIMARY),
    );
    bar_ui.add_space(16.0);

    // Nav buttons
    let plugins_active = state.active_tab == DashboardTab::Plugins;
    if refined_nav_button(&mut bar_ui, "Plugins", plugins_active).clicked() {
        state.active_tab = DashboardTab::Plugins;
        state.show_profile_menu = false;
    }
    bar_ui.add_space(4.0);

    let cloud_active = state.active_tab == DashboardTab::CloudLibrary;
    if refined_nav_button(&mut bar_ui, "Cloud Library", cloud_active).clicked() {
        state.active_tab = DashboardTab::CloudLibrary;
        state.show_profile_menu = false;
    }

    // Right Section: Settings & Profile (allocated from the right)
    let right_w = 160.0;
    let right_rect = Rect::from_min_size(
        Pos2::new(rect.right() - 16.0 - right_w, rect.top() + 6.0),
        Vec2::new(right_w, rect.height() - 12.0),
    );
    let mut right_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );

    // Profile button (avatar circle with initial "C")
    let profile_resp = render_profile_button(&mut right_ui, state.show_profile_menu);
    if profile_resp.clicked() {
        state.show_profile_menu = !state.show_profile_menu;
    }
    right_ui.add_space(8.0);

    // Settings button
    let settings_active = state.active_tab == DashboardTab::Settings;
    if refined_nav_button(&mut right_ui, "Settings", settings_active).clicked() {
        state.active_tab = DashboardTab::Settings;
        state.show_profile_menu = false;
    }

    // Center Section: Current project name in TEXT_SECONDARY
    let center_x = rect.center().x;
    let center_y = rect.center().y;

    let project_title = if let Some(selected_id) = &state.selected_project_id {
        state
            .recent_projects
            .iter()
            .find(|p| &p.id == selected_id)
            .map(|p| p.name.as_str())
            .unwrap_or("Dashboard")
    } else {
        "Dashboard"
    };

    let font = theme::font(Weight::Medium, 13.0);
    ui.painter().text(
        Pos2::new(center_x, center_y),
        Align2::CENTER_CENTER,
        project_title,
        font,
        theme::TEXT_SECONDARY,
    );
}

fn render_profile_button(ui: &mut Ui, is_open: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::click());
    let hovered = response.hovered();

    let (fill, text_color) = if is_open || hovered {
        (theme::ACCENT, theme::TEXT_ON_ACCENT)
    } else {
        (theme::MIDNIGHT_RAISED, theme::TEXT_SECONDARY)
    };
    let stroke_color = if is_open {
        theme::ACCENT
    } else {
        theme::BORDER_SUBTLE
    };

    ui.painter().circle_filled(rect.center(), 15.0, fill);
    ui.painter().circle_stroke(rect.center(), 15.0, Stroke::new(1.0, stroke_color));
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        "C",
        theme::font(Weight::SemiBold, 13.0),
        text_color,
    );
    response
}

// ─────────────────────────────────────────────────────────────────────────────
// LEFT SIDEBAR
// ─────────────────────────────────────────────────────────────────────────────

fn render_sidebar(ui: &mut Ui, rect: Rect, state: &mut DashboardState) {
    // Midnight Raised background
    ui.painter().rect_filled(rect, CornerRadius::ZERO, theme::MIDNIGHT_RAISED);
    // Subtle right divider
    ui.painter().line_segment(
        [rect.right_top(), rect.right_bottom()],
        Stroke::new(1.0, theme::BORDER_SUBTLE),
    );

    let margin = 12.0;
    let feedback_height = 48.0;
    let top_height = rect.height() - feedback_height;

    let upper_rect = Rect::from_min_size(
        rect.min,
        Vec2::new(rect.width(), top_height),
    ).shrink2(Vec2::new(margin, 14.0));

    let mut upper_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(upper_rect)
            .layout(Layout::top_down(Align::Min)),
    );

    // 1. "＋ New Project" accent button (full width)
    let avail_w = upper_ui.available_width();
    let btn_size = Vec2::new(avail_w, 36.0);
    let (btn_rect, btn_resp) = upper_ui.allocate_exact_size(btn_size, Sense::click());
    let btn_id = btn_resp.id;
    let hovered = btn_resp.hovered();
    let t = theme::animate(upper_ui.ctx(), btn_id.with("new-proj-btn"), if hovered { 1.0 } else { 0.0 }, theme::MOTION_FAST);
    let btn_fill = theme::lerp_color(theme::ACCENT, theme::ACCENT_HOVER, t);
    upper_ui.painter().rect_filled(btn_rect, CornerRadius::same(7), btn_fill);
    upper_ui.painter().text(
        btn_rect.center(),
        Align2::CENTER_CENTER,
        "＋  New Project",
        theme::font(Weight::Medium, 13.5),
        theme::TEXT_ON_ACCENT,
    );
    if btn_resp.clicked() {
        state.show_new_project_modal = true;
        state.new_project_name = "Untitled Project".into();
        state.show_profile_menu = false;
    }

    upper_ui.add_space(20.0);

    // 2. "RECENT PROJECTS" section header
    upper_ui.label(
        egui::RichText::new("R E C E N T   P R O J E C T S")
            .font(theme::font(Weight::Medium, 10.0))
            .color(theme::TEXT_TERTIARY),
    );

    upper_ui.add_space(8.0);

    // 3. Recent Projects List
    egui::ScrollArea::vertical()
        .id_salt("sidebar_projects")
        .auto_shrink([false, false])
        .show(&mut upper_ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);

            let projects = state.recent_projects.clone();
            for proj in projects {
                let is_selected = state.selected_project_id.as_deref() == Some(&proj.id);
                let (item_rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 40.0),
                    Sense::click(),
                );

                let hovered_item = resp.hovered();
                let fill = if is_selected {
                    theme::SURFACE_SELECTED
                } else if hovered_item {
                    theme::SURFACE_HOVER
                } else {
                    Color32::TRANSPARENT
                };

                ui.painter().rect_filled(item_rect, CornerRadius::same(5), fill);

                // 2px left accent stripe for selected item
                if is_selected {
                    let stripe_rect = Rect::from_min_size(
                        Pos2::new(item_rect.left(), item_rect.top()),
                        Vec2::new(2.0, item_rect.height()),
                    );
                    ui.painter().rect_filled(stripe_rect, CornerRadius::ZERO, theme::ACCENT);
                }

                // Small colored square per editor type
                let square_x = item_rect.left() + 10.0;
                let square_y = item_rect.center().y - 2.0;
                let sq_rect = Rect::from_min_size(
                    Pos2::new(square_x, square_y),
                    Vec2::new(5.0, 5.0),
                );
                ui.painter().rect_filled(sq_rect, CornerRadius::same(1), proj.editor.accent_color());

                // Project name
                let name_color = if is_selected || hovered_item {
                    theme::TEXT_PRIMARY
                } else {
                    theme::TEXT_SECONDARY
                };
                ui.painter().text(
                    Pos2::new(item_rect.left() + 22.0, item_rect.center().y - 7.0),
                    Align2::LEFT_CENTER,
                    &proj.name,
                    theme::font(Weight::Medium, 13.0),
                    name_color,
                );

                // Last edited timestamp
                ui.painter().text(
                    Pos2::new(item_rect.left() + 22.0, item_rect.center().y + 8.0),
                    Align2::LEFT_CENTER,
                    &proj.last_edited,
                    theme::font(Weight::Regular, 11.0),
                    theme::TEXT_TERTIARY,
                );

                if resp.clicked() {
                    state.selected_project_id = Some(proj.id.clone());
                    state.active_tab = DashboardTab::Projects;
                    state.show_profile_menu = false;
                }
            }
        });

    // 4. Bottom "Suggest a feature →" quiet link
    let bottom_rect = Rect::from_min_size(
        Pos2::new(rect.left(), rect.bottom() - feedback_height),
        Vec2::new(rect.width(), feedback_height),
    );

    ui.painter().line_segment(
        [bottom_rect.left_top(), bottom_rect.right_top()],
        Stroke::new(1.0, theme::BORDER_SUBTLE),
    );

    let fb_inner = bottom_rect.shrink2(Vec2::new(margin, 8.0));
    let mut fb_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(fb_inner)
            .layout(Layout::top_down(Align::Min)),
    );

    let (fb_rect, fb_resp) = fb_ui.allocate_exact_size(
        Vec2::new(fb_ui.available_width(), fb_inner.height()),
        Sense::click(),
    );

    let fb_hovered = fb_resp.hovered();
    let link_color = if fb_hovered {
        theme::TEXT_PRIMARY
    } else {
        theme::TEXT_SECONDARY
    };

    fb_ui.painter().text(
        Pos2::new(fb_rect.left() + 4.0, fb_rect.center().y),
        Align2::LEFT_CENTER,
        "Suggest a feature →",
        theme::font(Weight::Regular, 12.0),
        link_color,
    );

    if fb_resp.clicked() {
        state.show_feedback_modal = true;
        state.show_profile_menu = false;
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// MAIN DASHBOARD CONTENT AREA
// ─────────────────────────────────────────────────────────────────────────────

fn render_main_content(
    ui: &mut Ui,
    assets: &BrandAssets,
    rect: Rect,
    state: &mut DashboardState,
    action: &mut Option<Action>,
) {
    // Fill main application background: Midnight
    ui.painter().rect_filled(rect, CornerRadius::ZERO, theme::MIDNIGHT);

    let mut content_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );

    match state.active_tab {
        DashboardTab::Projects => {
            if let Some(selected_id) = state.selected_project_id.clone() {
                render_selected_project_view(&mut content_ui, rect, &selected_id, state, action);
            } else {
                render_welcome_empty_state(&mut content_ui, assets, rect, state);
            }
        }
        DashboardTab::Plugins => render_plugins_view(&mut content_ui, rect, state),
        DashboardTab::CloudLibrary => render_cloud_library_view(&mut content_ui, rect, state),
        DashboardTab::Settings => render_settings_view(&mut content_ui, rect, state),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// WELCOME & EMPTY-STATE VIEW
// ─────────────────────────────────────────────────────────────────────────────

fn render_welcome_empty_state(
    ui: &mut Ui,
    assets: &BrandAssets,
    bounds: Rect,
    state: &mut DashboardState,
) {
    // Subtle radial tonal variation on the background
    components::background_tonal_variation(ui.painter(), bounds);

    egui::ScrollArea::vertical()
        .id_salt("welcome_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(48.0);

            // 1. Center Hero / Welcome block
            ui.vertical_centered(|ui| {
                // Actual Splic logo badge (72x72)
                splic_logo_badge(ui, assets, 72.0);
                ui.add_space(22.0);

                // Heading: "Welcome to Splic"
                ui.add(egui::Label::new(
                    egui::RichText::new("Welcome to Splic")
                        .font(theme::font(Weight::SemiBold, 28.0))
                        .color(theme::TEXT_PRIMARY),
                ));
                ui.add_space(10.0);

                // Supporting text
                ui.add(egui::Label::new(
                    egui::RichText::new("You bring the vision. Splic does the editing.")
                        .font(theme::font(Weight::Regular, 15.0))
                        .color(theme::TEXT_SECONDARY),
                ));
                ui.add_space(28.0);

                // Accent primary CTA
                if accent_primary_button(ui, "New Project →", 42.0).clicked() {
                    state.show_new_project_modal = true;
                    state.new_project_name = "Untitled Project".into();
                }
            });

            ui.add_space(56.0);

            // Inner container for Recent Projects and Plugins sections
            let max_content_w = 920.0_f32.min(ui.available_width() - 64.0).max(300.0);
            let margin_x = ((ui.available_width() - max_content_w) * 0.5).max(32.0);

            let inner_rect = Rect::from_min_size(
                Pos2::new(ui.min_rect().left() + margin_x, ui.cursor().top()),
                Vec2::new(max_content_w, ui.available_height()),
            );

            let mut section_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(inner_rect)
                    .layout(Layout::top_down(Align::Min)),
            );

            // 2. Recent Projects Section
            section_ui.horizontal(|ui| {
                ui.add(egui::Label::new(
                    egui::RichText::new("Recent Projects")
                        .font(theme::font(Weight::SemiBold, 16.0))
                        .color(theme::TEXT_PRIMARY),
                ));
                ui.add_space(8.0);
                ui.add(egui::Label::new(
                    egui::RichText::new(format!("({} projects)", state.recent_projects.len()))
                        .font(theme::font(Weight::Regular, 12.0))
                        .color(theme::TEXT_TERTIARY),
                ));
            });

            section_ui.add_space(14.0);

            // Project cards grid
            render_project_cards_grid(&mut section_ui, state);

            section_ui.add_space(40.0);

            // 3. Your Plugins Section
            section_ui.horizontal(|ui| {
                ui.add(egui::Label::new(
                    egui::RichText::new("Your Plugins")
                        .font(theme::font(Weight::SemiBold, 16.0))
                        .color(theme::TEXT_PRIMARY),
                ));

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if refined_secondary_button(ui, "Manage", 28.0).clicked() {
                        state.active_tab = DashboardTab::Plugins;
                    }
                });
            });

            section_ui.add_space(14.0);

            // Plugin cards
            render_plugin_cards_row(&mut section_ui, state);

            section_ui.add_space(52.0);
        });
}

fn render_project_cards_grid(ui: &mut Ui, state: &mut DashboardState) {
    let avail_w = ui.available_width();
    let col_count = if avail_w > 820.0 {
        4
    } else if avail_w > 560.0 {
        3
    } else if avail_w > 360.0 {
        2
    } else {
        1
    };

    let gap = 12.0;
    let card_w = ((avail_w - (col_count - 1) as f32 * gap) / col_count as f32).max(180.0);
    let card_h = 180.0;
    let thumb_h = 100.0;

    let projects = state.recent_projects.clone();
    let mut selected_to_set = None;

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);

        for proj in &projects {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
            let hovered = resp.hovered();

            let fill = if hovered { theme::SURFACE_HOVER } else { theme::SURFACE };
            let stroke_color = if hovered { theme::BORDER_INTERACTIVE } else { theme::BORDER_SUBTLE };

            let radius = CornerRadius::same(10);
            ui.painter().rect_filled(rect, radius, fill);
            ui.painter().rect_stroke(rect, radius, Stroke::new(1.0, stroke_color), StrokeKind::Inside);

            // Thumbnail area: gradient left-to-right
            let thumb_rect = Rect::from_min_size(
                rect.min,
                Vec2::new(card_w, thumb_h),
            );
            let thumb_radius = CornerRadius {
                nw: 10,
                ne: 10,
                sw: 0,
                se: 0,
            };

            // Draw gradient via mesh (left = grad_a, right = grad_b)
            let col_a = proj.editor.grad_a();
            let col_b = proj.editor.grad_b();
            let mut mesh = egui::Mesh::default();
            mesh.vertices.push(egui::epaint::Vertex {
                pos: thumb_rect.left_top(),
                uv: egui::epaint::WHITE_UV,
                color: col_a,
            });
            mesh.vertices.push(egui::epaint::Vertex {
                pos: thumb_rect.right_top(),
                uv: egui::epaint::WHITE_UV,
                color: col_b,
            });
            mesh.vertices.push(egui::epaint::Vertex {
                pos: thumb_rect.right_bottom(),
                uv: egui::epaint::WHITE_UV,
                color: col_b,
            });
            mesh.vertices.push(egui::epaint::Vertex {
                pos: thumb_rect.left_bottom(),
                uv: egui::epaint::WHITE_UV,
                color: col_a,
            });
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            ui.painter().add(egui::Shape::mesh(mesh));

            // Clip the thumbnail corners with a filled rounded rect on top (overpaint corners)
            // We use a clip-safe approach: just stroke the outer border
            ui.painter().rect_stroke(
                thumb_rect,
                thumb_radius,
                Stroke::new(0.0, Color32::TRANSPARENT),
                StrokeKind::Inside,
            );

            // Editor name as faint watermark text
            let watermark_color = Color32::from_rgba_unmultiplied(255, 255, 255, 30);
            ui.painter().text(
                thumb_rect.center(),
                Align2::CENTER_CENTER,
                proj.editor.name(),
                theme::font(Weight::SemiBold, 10.0),
                watermark_color,
            );

            // Film-strip corner marks (4px lines at each corner)
            let corner_color = Color32::from_rgba_unmultiplied(255, 255, 255, 50);
            let mark_len = 6.0;
            let mark_w_px = 1.0;
            // top-left
            ui.painter().line_segment([thumb_rect.left_top(), Pos2::new(thumb_rect.left() + mark_len, thumb_rect.top())], Stroke::new(mark_w_px, corner_color));
            ui.painter().line_segment([thumb_rect.left_top(), Pos2::new(thumb_rect.left(), thumb_rect.top() + mark_len)], Stroke::new(mark_w_px, corner_color));
            // top-right
            ui.painter().line_segment([thumb_rect.right_top(), Pos2::new(thumb_rect.right() - mark_len, thumb_rect.top())], Stroke::new(mark_w_px, corner_color));
            ui.painter().line_segment([thumb_rect.right_top(), Pos2::new(thumb_rect.right(), thumb_rect.top() + mark_len)], Stroke::new(mark_w_px, corner_color));
            // bottom-left
            ui.painter().line_segment([thumb_rect.left_bottom(), Pos2::new(thumb_rect.left() + mark_len, thumb_rect.bottom())], Stroke::new(mark_w_px, corner_color));
            ui.painter().line_segment([thumb_rect.left_bottom(), Pos2::new(thumb_rect.left(), thumb_rect.bottom() - mark_len)], Stroke::new(mark_w_px, corner_color));
            // bottom-right
            ui.painter().line_segment([thumb_rect.right_bottom(), Pos2::new(thumb_rect.right() - mark_len, thumb_rect.bottom())], Stroke::new(mark_w_px, corner_color));
            ui.painter().line_segment([thumb_rect.right_bottom(), Pos2::new(thumb_rect.right(), thumb_rect.bottom() - mark_len)], Stroke::new(mark_w_px, corner_color));

            // Duration badge (bottom-right of thumbnail)
            if let Some(dur) = &proj.duration {
                let dur_font = theme::font(Weight::Medium, 10.0);
                let dur_w = components::measure(ui, dur, &dur_font, theme::TEXT_SECONDARY) + 10.0;
                let dur_rect = Rect::from_min_size(
                    Pos2::new(thumb_rect.right() - dur_w - 6.0, thumb_rect.bottom() - 20.0),
                    Vec2::new(dur_w, 16.0),
                );
                ui.painter().rect_filled(
                    dur_rect,
                    CornerRadius::same(4),
                    Color32::from_rgba_unmultiplied(0x0B, 0x0D, 0x14, 217),
                );
                ui.painter().text(
                    dur_rect.center(),
                    Align2::CENTER_CENTER,
                    dur,
                    dur_font,
                    theme::TEXT_SECONDARY,
                );
            }

            // Project name
            let name_y = rect.top() + thumb_h + 14.0;
            ui.painter().text(
                Pos2::new(rect.left() + 10.0, name_y),
                Align2::LEFT_CENTER,
                &proj.name,
                theme::font(Weight::Medium, 13.0),
                theme::TEXT_PRIMARY,
            );

            // Editor badge pill
            let badge_y = name_y + 16.0;
            let badge_font = theme::font(Weight::Medium, 9.0);
            let badge_text_w = components::measure(ui, proj.editor.name(), &badge_font, theme::ACCENT);
            let badge_rect = Rect::from_min_size(
                Pos2::new(rect.left() + 10.0, badge_y - 7.0),
                Vec2::new(badge_text_w + 10.0, 14.0),
            );
            ui.painter().rect_filled(badge_rect, CornerRadius::same(7), theme::ACCENT_DIM);
            ui.painter().text(
                badge_rect.center(),
                Align2::CENTER_CENTER,
                proj.editor.name(),
                badge_font,
                theme::ACCENT,
            );

            // Last edited
            ui.painter().text(
                Pos2::new(rect.left() + 10.0, badge_y + 14.0),
                Align2::LEFT_CENTER,
                &proj.last_edited,
                theme::font(Weight::Regular, 11.0),
                theme::TEXT_TERTIARY,
            );

            if resp.clicked() {
                selected_to_set = Some(proj.id.clone());
            }
        }
    });

    if let Some(id) = selected_to_set {
        state.selected_project_id = Some(id);
    }
}

fn render_plugin_cards_row(ui: &mut Ui, state: &DashboardState) {
    let avail_w = ui.available_width();
    let col_count = if avail_w > 720.0 { 3 } else { 1 };
    let gap = 12.0;
    let card_w = ((avail_w - (col_count - 1) as f32 * gap) / col_count as f32).max(180.0);
    let card_h = 120.0;
    let stripe_w = 4.0;

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);

        for plugin in &state.plugins {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::hover());
            let hovered = resp.hovered();

            let fill = if hovered { theme::SURFACE_HOVER } else { theme::SURFACE };
            let radius = CornerRadius::same(8);

            // Left accent stripe
            let stripe_color = if plugin.enabled { theme::ACCENT } else { theme::TEXT_TERTIARY };
            let stripe_rect = Rect::from_min_size(rect.min, Vec2::new(stripe_w, rect.height()));
            ui.painter().rect_filled(
                stripe_rect,
                CornerRadius { nw: 8, ne: 0, sw: 8, se: 0 },
                stripe_color,
            );

            // Main card area inset from left stripe
            let card_inner = Rect::from_min_max(
                Pos2::new(rect.left() + stripe_w, rect.top()),
                rect.max,
            );
            ui.painter().rect_filled(card_inner, CornerRadius { nw: 0, ne: 8, sw: 0, se: 8 }, fill);
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, theme::BORDER_SUBTLE),
                StrokeKind::Inside,
            );

            let content_x = rect.left() + stripe_w + 12.0;

            // Plugin name
            ui.painter().text(
                Pos2::new(content_x, rect.top() + 20.0),
                Align2::LEFT_CENTER,
                &plugin.name,
                theme::font(Weight::SemiBold, 14.0),
                theme::TEXT_PRIMARY,
            );

            // Status: "INACTIVE" label for disabled plugins
            if !plugin.enabled {
                ui.painter().text(
                    Pos2::new(rect.right() - 14.0, rect.top() + 20.0),
                    Align2::RIGHT_CENTER,
                    "INACTIVE",
                    theme::font(Weight::Medium, 10.0),
                    theme::TEXT_TERTIARY,
                );
            }

            // Category with ⬥ prefix
            ui.painter().text(
                Pos2::new(content_x, rect.top() + 38.0),
                Align2::LEFT_CENTER,
                &format!("⬥ {}", plugin.category),
                theme::font(Weight::Regular, 11.0),
                theme::TEXT_TERTIARY,
            );

            // Description (wrapping)
            let desc_rect = Rect::from_min_max(
                Pos2::new(content_x, rect.top() + 52.0),
                Pos2::new(rect.right() - 14.0, rect.bottom() - 10.0),
            );
            let mut desc_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(desc_rect)
                    .layout(Layout::top_down(Align::Min)),
            );
            desc_ui.add(
                egui::Label::new(
                    egui::RichText::new(&plugin.description)
                        .font(theme::font(Weight::Regular, 12.0))
                        .color(theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
        }
    });
}

// ─────────────────────────────────────────────────────────────────────────────
// SELECTED PROJECT VIEW (Workspace Staging)
// ─────────────────────────────────────────────────────────────────────────────

fn render_selected_project_view(
    ui: &mut Ui,
    bounds: Rect,
    project_id: &str,
    state: &mut DashboardState,
    action: &mut Option<Action>,
) {
    let project = state
        .recent_projects
        .iter()
        .find(|p| p.id == project_id)
        .cloned();

    let Some(proj) = project else {
        state.selected_project_id = None;
        return;
    };

    let max_w = 760.0_f32.min(bounds.width() - 64.0).max(320.0);
    let margin_x = (bounds.width() - max_w) * 0.5;

    let view_rect = Rect::from_min_size(
        Pos2::new(bounds.left() + margin_x, bounds.top() + 32.0),
        Vec2::new(max_w, bounds.height() - 64.0),
    );

    let mut view_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(view_rect)
            .layout(Layout::top_down(Align::Min)),
    );

    // Navigation breadcrumbs & Deselect
    view_ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Dashboard / Recent Projects")
                .font(theme::font(Weight::Regular, 13.0))
                .color(theme::TEXT_TERTIARY),
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if refined_secondary_button(ui, "Back to Welcome", 28.0).clicked() {
                state.selected_project_id = None;
            }
        });
    });

    view_ui.add_space(20.0);

    // Main Project Card
    egui::Frame::NONE
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(28, 24))
        .show(&mut view_ui, |ui| {
            ui.add(egui::Label::new(
                egui::RichText::new(&proj.name)
                    .font(theme::font(Weight::SemiBold, 24.0))
                    .color(theme::TEXT_PRIMARY),
            ));
            ui.add_space(4.0);
            ui.add(egui::Label::new(
                egui::RichText::new(format!("Configured for {}", proj.editor.name()))
                    .font(theme::font(Weight::Regular, 13.5))
                    .color(theme::TEXT_SECONDARY),
            ));

            ui.add_space(24.0);

            // Technical specs grid
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("TARGET EDITOR")
                            .font(theme::font(Weight::Medium, 11.0))
                            .color(theme::TEXT_TERTIARY),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(proj.editor.name())
                            .font(theme::font(Weight::Medium, 14.0))
                            .color(theme::TEXT_PRIMARY),
                    );
                });

                ui.add_space(40.0);

                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("DURATION")
                            .font(theme::font(Weight::Medium, 11.0))
                            .color(theme::TEXT_TERTIARY),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(proj.duration.as_deref().unwrap_or("00:00"))
                            .font(theme::font(Weight::Medium, 14.0))
                            .color(theme::TEXT_PRIMARY),
                    );
                });

                ui.add_space(40.0);

                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("LAST MODIFIED")
                            .font(theme::font(Weight::Medium, 11.0))
                            .color(theme::TEXT_TERTIARY),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(&proj.last_edited)
                            .font(theme::font(Weight::Medium, 14.0))
                            .color(theme::TEXT_PRIMARY),
                    );
                });

                ui.add_space(40.0);

                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("RESOLUTION")
                            .font(theme::font(Weight::Medium, 11.0))
                            .color(theme::TEXT_TERTIARY),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new("3840×2160 (4K UHD) @ 60fps")
                            .font(theme::font(Weight::Medium, 14.0))
                            .color(theme::TEXT_PRIMARY),
                    );
                });
            });

            ui.add_space(28.0);

            // Actions row
            ui.horizontal(|ui| {
                let editor_btn_text = format!("Open in {}", proj.editor.name());
                if accent_primary_button(ui, &editor_btn_text, 40.0).clicked() {
                    *action = Some(Action::OpenEditor);
                }

                ui.add_space(12.0);

                if refined_secondary_button(ui, "Close Project", 40.0).clicked() {
                    state.selected_project_id = None;
                }
            });
        });
}

// ─────────────────────────────────────────────────────────────────────────────
// PLUGINS VIEW
// ─────────────────────────────────────────────────────────────────────────────

fn render_plugins_view(ui: &mut Ui, bounds: Rect, state: &mut DashboardState) {
    let max_w = 840.0_f32.min(bounds.width() - 64.0).max(320.0);
    let margin_x = (bounds.width() - max_w) * 0.5;

    let view_rect = Rect::from_min_size(
        Pos2::new(bounds.left() + margin_x, bounds.top() + 32.0),
        Vec2::new(max_w, bounds.height() - 64.0),
    );

    let mut view_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(view_rect)
            .layout(Layout::top_down(Align::Min)),
    );

    view_ui.horizontal(|ui| {
        if refined_secondary_button(ui, "← Back to Projects", 30.0).clicked() {
            state.active_tab = DashboardTab::Projects;
        }
    });

    view_ui.add_space(20.0);

    view_ui.add(egui::Label::new(
        egui::RichText::new("Plugins & Extensions")
            .font(theme::font(Weight::SemiBold, 24.0))
            .color(theme::TEXT_PRIMARY),
    ));
    view_ui.add_space(4.0);
    view_ui.add(egui::Label::new(
        egui::RichText::new("Extend your Splic editing workflows with native plugins and AI toolkits.")
            .font(theme::font(Weight::Regular, 14.0))
            .color(theme::TEXT_SECONDARY),
    ));

    view_ui.add_space(24.0);

    for i in 0..state.plugins.len() {
        let plugin = state.plugins[i].clone();
        egui::Frame::NONE
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(20, 16))
            .show(&mut view_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(&plugin.name)
                                    .font(theme::font(Weight::SemiBold, 15.0))
                                    .color(theme::TEXT_PRIMARY),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(&plugin.version)
                                    .font(theme::font(Weight::Regular, 11.0))
                                    .color(theme::TEXT_TERTIARY),
                            );
                        });
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new(&plugin.description)
                                .font(theme::font(Weight::Regular, 12.5))
                                .color(theme::TEXT_SECONDARY),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let btn_label = if plugin.enabled { "Disable" } else { "Enable" };
                        if refined_secondary_button(ui, btn_label, 30.0).clicked() {
                            state.plugins[i].enabled = !state.plugins[i].enabled;
                        }
                    });
                });
            });

        view_ui.add_space(10.0);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// CLOUD LIBRARY VIEW
// ─────────────────────────────────────────────────────────────────────────────

fn render_cloud_library_view(ui: &mut Ui, bounds: Rect, state: &mut DashboardState) {
    let max_w = 840.0_f32.min(bounds.width() - 64.0).max(320.0);
    let margin_x = (bounds.width() - max_w) * 0.5;

    let view_rect = Rect::from_min_size(
        Pos2::new(bounds.left() + margin_x, bounds.top() + 32.0),
        Vec2::new(max_w, bounds.height() - 64.0),
    );

    let mut view_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(view_rect)
            .layout(Layout::top_down(Align::Min)),
    );

    view_ui.horizontal(|ui| {
        if refined_secondary_button(ui, "← Back to Projects", 30.0).clicked() {
            state.active_tab = DashboardTab::Projects;
        }
    });

    view_ui.add_space(20.0);

    view_ui.add(egui::Label::new(
        egui::RichText::new("Cloud Library")
            .font(theme::font(Weight::SemiBold, 24.0))
            .color(theme::TEXT_PRIMARY),
    ));
    view_ui.add_space(4.0);
    view_ui.add(egui::Label::new(
        egui::RichText::new("Shared bins, media assets, team presets, and cloud sync across your devices.")
            .font(theme::font(Weight::Regular, 14.0))
            .color(theme::TEXT_SECONDARY),
    ));

    view_ui.add_space(24.0);

    // Storage status card
    egui::Frame::NONE
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(20, 18))
        .show(&mut view_ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Cloud Storage:")
                        .font(theme::font(Weight::Medium, 13.0))
                        .color(theme::TEXT_SECONDARY),
                );
                ui.label(
                    egui::RichText::new("42.8 GB of 1.0 TB used (4.2%)")
                        .font(theme::font(Weight::Medium, 13.0))
                        .color(theme::TEXT_PRIMARY),
                );
            });
            ui.add_space(8.0);
            let bar_h = 6.0;
            let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), bar_h), Sense::hover());
            ui.painter().rect_filled(bar_rect, CornerRadius::same(3), theme::SURFACE_HOVER);
            let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(bar_rect.width() * 0.042, bar_h));
            ui.painter().rect_filled(fill_rect, CornerRadius::same(3), theme::ACCENT);
        });

    view_ui.add_space(16.0);

    let categories = [
        ("B-Roll & Raw Footage", "18 clips • 34.2 GB"),
        ("Sound Effects & Foley", "142 audio files • 2.1 GB"),
        ("Motion Graphic Templates", "12 templates • 4.8 GB"),
        ("Shared LUTs & Grading Presets", "28 color profiles • 120 MB"),
    ];

    for (name, meta) in categories {
        egui::Frame::NONE
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(20, 14))
            .show(&mut view_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(name)
                                .font(theme::font(Weight::Medium, 14.0))
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new(meta)
                                .font(theme::font(Weight::Regular, 11.5))
                                .color(theme::TEXT_TERTIARY),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        refined_secondary_button(ui, "Open Bin", 28.0);
                    });
                });
            });

        view_ui.add_space(8.0);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// SETTINGS VIEW
// ─────────────────────────────────────────────────────────────────────────────

fn render_settings_view(ui: &mut Ui, bounds: Rect, state: &mut DashboardState) {
    let max_w = 840.0_f32.min(bounds.width() - 64.0).max(320.0);
    let margin_x = (bounds.width() - max_w) * 0.5;

    let view_rect = Rect::from_min_size(
        Pos2::new(bounds.left() + margin_x, bounds.top() + 32.0),
        Vec2::new(max_w, bounds.height() - 64.0),
    );

    let mut view_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(view_rect)
            .layout(Layout::top_down(Align::Min)),
    );

    view_ui.horizontal(|ui| {
        if refined_secondary_button(ui, "← Back to Projects", 30.0).clicked() {
            state.active_tab = DashboardTab::Projects;
        }
    });

    view_ui.add_space(20.0);

    view_ui.add(egui::Label::new(
        egui::RichText::new("Application Settings")
            .font(theme::font(Weight::SemiBold, 24.0))
            .color(theme::TEXT_PRIMARY),
    ));
    view_ui.add_space(4.0);
    view_ui.add(egui::Label::new(
        egui::RichText::new("Configure workspace defaults, editor preferences, and display styling.")
            .font(theme::font(Weight::Regular, 14.0))
            .color(theme::TEXT_SECONDARY),
    ));

    view_ui.add_space(24.0);

    let settings = [
        ("Theme", "Splic Midnight (Dark system)", "Active"),
        ("Hardware Acceleration", "Vulkan / Metal / DirectX 12 Compute", "Enabled"),
        ("Autosave Interval", "Save active project state in background", "Every 3 mins"),
        ("Cache Directory", "~/.cache/splic/media_cache", "Default"),
    ];

    for (title, desc, status) in settings {
        egui::Frame::NONE
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(20, 14))
            .show(&mut view_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(title)
                                .font(theme::font(Weight::Medium, 14.0))
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new(desc)
                                .font(theme::font(Weight::Regular, 12.0))
                                .color(theme::TEXT_SECONDARY),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(status)
                                .font(theme::font(Weight::Medium, 12.0))
                                .color(theme::TEXT_PRIMARY),
                        );
                    });
                });
            });

        view_ui.add_space(8.0);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PROFILE MENU DROPDOWN
// ─────────────────────────────────────────────────────────────────────────────

fn render_profile_menu(
    ui: &mut Ui,
    bounds: Rect,
    state: &mut DashboardState,
    action: &mut Option<Action>,
) {
    let menu_w = 220.0;
    let menu_h = 168.0;
    let menu_rect = Rect::from_min_size(
        Pos2::new(bounds.right() - menu_w - 16.0, bounds.top() + 52.0),
        Vec2::new(menu_w, menu_h),
    );

    let painter = ui.painter();
    painter.rect_filled(menu_rect, CornerRadius::same(8), theme::SURFACE);
    painter.rect_stroke(
        menu_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );

    let mut menu_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(menu_rect.shrink(12.0))
            .layout(Layout::top_down(Align::Min)),
    );

    // Avatar circle + name
    menu_ui.horizontal(|ui| {
        let (av_rect, _) = ui.allocate_exact_size(Vec2::new(32.0, 32.0), Sense::hover());
        ui.painter().circle_filled(av_rect.center(), 16.0, theme::ACCENT);
        ui.painter().text(
            av_rect.center(),
            Align2::CENTER_CENTER,
            "C",
            theme::font(Weight::SemiBold, 14.0),
            Color32::WHITE,
        );
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("Splic Creator")
                    .font(theme::font(Weight::SemiBold, 13.0))
                    .color(theme::TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new("creator@splic.video")
                    .font(theme::font(Weight::Regular, 11.0))
                    .color(theme::TEXT_SECONDARY),
            );
        });
    });

    menu_ui.add_space(10.0);
    menu_ui.painter().line_segment(
        [
            Pos2::new(menu_rect.left(), menu_ui.cursor().top()),
            Pos2::new(menu_rect.right(), menu_ui.cursor().top()),
        ],
        Stroke::new(1.0, theme::BORDER_SUBTLE),
    );
    menu_ui.add_space(8.0);

    // Preferences shortcut
    let (set_rect, set_resp) = menu_ui.allocate_exact_size(
        Vec2::new(menu_ui.available_width(), 28.0),
        Sense::click(),
    );
    if set_resp.hovered() {
        menu_ui.painter().rect_filled(set_rect, CornerRadius::same(4), theme::SURFACE_HOVER);
    }
    menu_ui.painter().text(
        Pos2::new(set_rect.left() + 6.0, set_rect.center().y),
        Align2::LEFT_CENTER,
        "Preferences",
        theme::font(Weight::Regular, 13.0),
        theme::TEXT_PRIMARY,
    );
    if set_resp.clicked() {
        state.active_tab = DashboardTab::Settings;
        state.show_profile_menu = false;
    }

    menu_ui.add_space(4.0);

    // Sign out button
    let (so_rect, so_resp) = menu_ui.allocate_exact_size(
        Vec2::new(menu_ui.available_width(), 28.0),
        Sense::click(),
    );
    if so_resp.hovered() {
        menu_ui.painter().rect_filled(so_rect, CornerRadius::same(4), theme::SURFACE_HOVER);
    }
    menu_ui.painter().text(
        Pos2::new(so_rect.left() + 6.0, so_rect.center().y),
        Align2::LEFT_CENTER,
        "Sign out",
        theme::font(Weight::Regular, 13.0),
        theme::TEXT_PRIMARY,
    );
    if so_resp.clicked() {
        state.show_profile_menu = false;
        *action = Some(Action::SignOut);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// NEW PROJECT MODAL
// ─────────────────────────────────────────────────────────────────────────────

fn render_new_project_modal(ui: &mut Ui, bounds: Rect, state: &mut DashboardState) {
    // Dim background overlay
    ui.painter().rect_filled(
        bounds,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(0x0B, 0x0D, 0x14, 190),
    );

    let modal_w = 480.0_f32.min(bounds.width() - 32.0);
    let modal_h = 430.0;
    let modal_rect = Rect::from_center_size(bounds.center(), Vec2::new(modal_w, modal_h));

    let painter = ui.painter();
    painter.rect_filled(modal_rect, CornerRadius::same(12), theme::SURFACE);
    painter.rect_stroke(
        modal_rect,
        CornerRadius::same(12),
        Stroke::new(1.0, theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );

    let mut modal_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(modal_rect.shrink(26.0))
            .layout(Layout::top_down(Align::Min)),
    );

    // Title & Subtitle
    modal_ui.label(
        egui::RichText::new("Create New Project")
            .font(theme::font(Weight::SemiBold, 20.0))
            .color(theme::TEXT_PRIMARY),
    );
    modal_ui.add_space(4.0);
    modal_ui.label(
        egui::RichText::new("Name your project and select an editor to begin.")
            .font(theme::font(Weight::Regular, 13.0))
            .color(theme::TEXT_SECONDARY),
    );

    modal_ui.add_space(20.0);

    // Project Name Label & Input
    modal_ui.label(
        egui::RichText::new("PROJECT NAME")
            .font(theme::font(Weight::Medium, 11.0))
            .color(theme::TEXT_TERTIARY),
    );
    modal_ui.add_space(6.0);

    let input_frame = egui::Frame::NONE
        .fill(theme::SURFACE_HOVER)
        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(12, 8));

    input_frame.show(&mut modal_ui, |ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.new_project_name)
                .font(theme::font(Weight::Medium, 13.5))
                .text_color(theme::TEXT_PRIMARY)
                .frame(egui::Frame::NONE)
                .desired_width(f32::INFINITY),
        );
    });

    modal_ui.add_space(20.0);

    // Editor Choice Selection
    modal_ui.label(
        egui::RichText::new("SELECT EDITOR")
            .font(theme::font(Weight::Medium, 11.0))
            .color(theme::TEXT_TERTIARY),
    );
    modal_ui.add_space(8.0);

    let editors = [
        EditorKind::FilmCraft,
        EditorKind::EffectCraft,
        EditorKind::LightCraft,
    ];

    for editor in editors {
        let is_selected = state.new_project_editor == editor;
        let (card_rect, card_resp) = modal_ui.allocate_exact_size(
            Vec2::new(modal_ui.available_width(), 46.0),
            Sense::click(),
        );

        let hovered = card_resp.hovered();
        let fill = if is_selected {
            theme::SURFACE_SELECTED
        } else if hovered {
            theme::SURFACE_HOVER
        } else {
            Color32::from_rgb(0x10, 0x13, 0x1C)
        };

        let stroke = if is_selected {
            Stroke::new(1.0, theme::ACCENT)
        } else {
            Stroke::new(1.0, theme::BORDER_SUBTLE)
        };

        let radius = CornerRadius::same(6);
        modal_ui.painter().rect_filled(card_rect, radius, fill);
        modal_ui.painter().rect_stroke(card_rect, radius, stroke, StrokeKind::Inside);

        // 2px left accent stripe for selected
        if is_selected {
            let stripe_rect = Rect::from_min_size(
                card_rect.min,
                Vec2::new(2.0, card_rect.height()),
            );
            modal_ui.painter().rect_filled(stripe_rect, CornerRadius::ZERO, theme::ACCENT);
        }

        // Editor name
        modal_ui.painter().text(
            Pos2::new(card_rect.left() + 14.0, card_rect.center().y - 7.0),
            Align2::LEFT_CENTER,
            editor.name(),
            theme::font(Weight::Medium, 13.0),
            theme::TEXT_PRIMARY,
        );

        // Editor role description
        modal_ui.painter().text(
            Pos2::new(card_rect.left() + 14.0, card_rect.center().y + 8.0),
            Align2::LEFT_CENTER,
            editor.role(),
            theme::font(Weight::Regular, 11.0),
            theme::TEXT_SECONDARY,
        );

        // Selection indicator on right
        let dot_pos = Pos2::new(card_rect.right() - 16.0, card_rect.center().y);
        if is_selected {
            modal_ui.painter().circle_filled(dot_pos, 4.0, theme::ACCENT);
        } else {
            modal_ui.painter().circle_stroke(dot_pos, 4.0, Stroke::new(1.0, theme::TEXT_TERTIARY));
        }

        if card_resp.clicked() {
            state.new_project_editor = editor;
        }

        modal_ui.add_space(4.0);
    }

    modal_ui.add_space(16.0);

    // Modal Action Buttons
    modal_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if accent_primary_button(ui, "Create Project", 38.0).clicked() {
            let name = if state.new_project_name.trim().is_empty() {
                "Untitled Project".to_owned()
            } else {
                state.new_project_name.trim().to_owned()
            };

            let new_id = format!("proj_{}", state.recent_projects.len() + 1);
            let new_proj = RecentProject {
                id: new_id.clone(),
                name,
                duration: Some("00:00".into()),
                last_edited: "Just now".into(),
                editor: state.new_project_editor,
            };

            state.recent_projects.insert(0, new_proj);
            state.selected_project_id = Some(new_id);
            state.active_tab = DashboardTab::Projects;
            state.show_new_project_modal = false;
        }

        ui.add_space(10.0);

        if refined_secondary_button(ui, "Cancel", 38.0).clicked() {
            state.show_new_project_modal = false;
        }
    });
}

// ─────────────────────────────────────────────────────────────────────────────
// FEEDBACK MODAL
// ─────────────────────────────────────────────────────────────────────────────

fn render_feedback_modal(ui: &mut Ui, bounds: Rect, state: &mut DashboardState) {
    ui.painter().rect_filled(
        bounds,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(0x0B, 0x0D, 0x14, 190),
    );

    let modal_w = 440.0_f32.min(bounds.width() - 32.0);
    let modal_h = 300.0;
    let modal_rect = Rect::from_center_size(bounds.center(), Vec2::new(modal_w, modal_h));

    let painter = ui.painter();
    painter.rect_filled(modal_rect, CornerRadius::same(12), theme::SURFACE);
    painter.rect_stroke(
        modal_rect,
        CornerRadius::same(12),
        Stroke::new(1.0, theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );

    let mut modal_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(modal_rect.shrink(24.0))
            .layout(Layout::top_down(Align::Min)),
    );

    modal_ui.label(
        egui::RichText::new("Suggest a Feature")
            .font(theme::font(Weight::SemiBold, 18.0))
            .color(theme::TEXT_PRIMARY),
    );
    modal_ui.add_space(4.0);
    modal_ui.label(
        egui::RichText::new("Share ideas, tools, or integrations you'd like to see in Splic.")
            .font(theme::font(Weight::Regular, 12.5))
            .color(theme::TEXT_SECONDARY),
    );

    modal_ui.add_space(16.0);

    if state.feedback_submitted {
        modal_ui.vertical_centered(|ui| {
            ui.add_space(20.0);
            ui.label(
                egui::RichText::new("Thank you for your feedback!")
                    .font(theme::font(Weight::Medium, 14.0))
                    .color(theme::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Your ideas help direct the next creative tools in Splic.")
                    .font(theme::font(Weight::Regular, 12.0))
                    .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(24.0);
            if accent_primary_button(ui, "Close", 34.0).clicked() {
                state.show_feedback_modal = false;
                state.feedback_submitted = false;
                state.feedback_text.clear();
            }
        });
    } else {
        let input_frame = egui::Frame::NONE
            .fill(theme::SURFACE_HOVER)
            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8));

        input_frame.show(&mut modal_ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut state.feedback_text)
                    .font(theme::font(Weight::Regular, 13.0))
                    .text_color(theme::TEXT_PRIMARY)
                    .frame(egui::Frame::NONE)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            );
        });

        modal_ui.add_space(18.0);

        modal_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if accent_primary_button(ui, "Submit Feedback", 34.0).clicked() {
                state.feedback_submitted = true;
            }

            ui.add_space(10.0);

            if refined_secondary_button(ui, "Cancel", 34.0).clicked() {
                state.show_feedback_modal = false;
                state.feedback_text.clear();
            }
        });
    }
}
