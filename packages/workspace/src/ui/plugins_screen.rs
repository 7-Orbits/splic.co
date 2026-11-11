//! Plugins page — full two-pane plugins manager.
//!
//! Layout:
//!   - Header strip  (WORKSPACE label + "Plugins" H1 + header actions)
//!   - Left pane (430px): search + filter tabs + category chips + grouped list + legend
//!   - Right pane (flex):  detail panel with Overview / Agent Skills / Changelog / Permissions tabs
//!
//! All state is in-memory via [`PluginsPageState`]. No backend, no API calls.
//!
//! Mock data lives in [`default_plugins`]. Swap that function for a real source later.

use egui::{
    Align, Align2, Color32, CornerRadius, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use super::components::{
    draw_nav_icon, draw_search_icon, draw_sparkle, measure, monochrome_primary_button,
    monochrome_secondary_button,
};
use crate::ui::dashboard_screen::DashboardTab;
use crate::theme::{self, Weight};

// ─────────────────────────────────────────────────────────────────────────────
// DATA MODEL  (equivalent to plugins.mock.ts)
// ─────────────────────────────────────────────────────────────────────────────

/// Plugin installation/activation status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PluginStatus {
    /// Installed and active.
    Enabled,
    /// Installed but disabled by user.
    Disabled,
    /// Installed with an update pending.
    UpdateAvailable,
    /// Not installed.
    NotInstalled,
}

/// A single tool capability surfaced by a plugin.
#[derive(Debug, Clone)]
pub(crate) struct PluginTool {
    pub(crate) title: String,
    pub(crate) description: String,
}

/// One entry in the plugin's version history.
#[derive(Debug, Clone)]
pub(crate) struct ChangelogEntry {
    pub(crate) version: String,
    pub(crate) date: String,
    pub(crate) notes: Vec<String>,
}

/// Full plugin data record.
#[derive(Debug, Clone)]
pub(crate) struct PluginData {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) version: String,
    pub(crate) publisher: String,
    pub(crate) installs: String,
    pub(crate) size: String,
    pub(crate) updated: String,
    pub(crate) category: String,
    pub(crate) description: String,
    pub(crate) long_description: String,
    pub(crate) tools: Vec<PluginTool>,
    pub(crate) agent_prompts: Vec<String>,
    pub(crate) compat_splic: String,
    pub(crate) compat_platforms: String,
    pub(crate) permissions: Vec<String>,
    pub(crate) changelog: Vec<ChangelogEntry>,
    pub(crate) status: PluginStatus,
    /// Only meaningful when status == UpdateAvailable.
    pub(crate) pending_version: Option<String>,
}

/// Build the initial plugin catalog used as mock data.
pub(crate) fn default_plugins() -> Vec<PluginData> {
    vec![
        PluginData {
            id: "gaming-pack".into(),
            name: "Gaming Pack".into(),
            version: "1.4.2".into(),
            publisher: "7.Orbits".into(),
            installs: "12.4k".into(),
            size: "8.2 MB".into(),
            updated: "Oct 2026".into(),
            category: "Capture".into(),
            description: "Highlight detection, kill-feed cuts.".into(),
            long_description: "Detects highlights from gameplay audio and HUD events, then proposes precise cuts. Integrates with the Splic Agent to auto-label scenes and generate montage timelines in seconds.".into(),
            tools: vec![
                PluginTool { title: "Highlight Detector".into(), description: "Finds high-energy moments from audio peaks and HUD overlays.".into() },
                PluginTool { title: "Kill-Feed Cutter".into(), description: "Cuts directly at in-game kill events using pixel analysis.".into() },
                PluginTool { title: "Score Overlay".into(), description: "Reads score HUD and stamps cuts at score changes.".into() },
                PluginTool { title: "Clip Rater".into(), description: "Scores each clip segment by intensity for ranking.".into() },
            ],
            agent_prompts: vec![
                "Find all the best kills in my gameplay".into(),
                "Cut highlights from my last session".into(),
                "Build a montage from top moments".into(),
            ],
            compat_splic: ">= 1.2".into(),
            compat_platforms: "Windows, macOS".into(),
            permissions: vec![
                "Read project media".into(),
                "Use AI agent".into(),
            ],
            changelog: vec![
                ChangelogEntry {
                    version: "1.4.2".into(), date: "Oct 2026".into(),
                    notes: vec!["Improved HUD detection accuracy".into(), "Fixed false positives on tutorial screens".into()],
                },
                ChangelogEntry {
                    version: "1.4.0".into(), date: "Aug 2026".into(),
                    notes: vec!["Added Kill-Feed Cutter tool".into(), "Agent prompt improvements".into()],
                },
                ChangelogEntry {
                    version: "1.3.1".into(), date: "Jun 2026".into(),
                    notes: vec!["Bug fixes and stability improvements".into()],
                },
            ],
            status: PluginStatus::Enabled,
            pending_version: None,
        },
        PluginData {
            id: "podcast-toolkit".into(),
            name: "Podcast Toolkit".into(),
            version: "1.9.0".into(),
            publisher: "7.Orbits".into(),
            installs: "8.1k".into(),
            size: "5.6 MB".into(),
            updated: "Sep 2026".into(),
            category: "Audio".into(),
            description: "Filler removal, multicam switching.".into(),
            long_description: "Removes filler words and silence gaps in one click, then intelligently switches between camera angles based on who is speaking.".into(),
            tools: vec![
                PluginTool { title: "Silence Remover".into(), description: "Detects and cuts silent gaps below a configurable threshold.".into() },
                PluginTool { title: "Filler Word Cutter".into(), description: "Transcribes speech and removes um, uh, and like.".into() },
                PluginTool { title: "Multicam Switcher".into(), description: "Switches active camera based on speaker detection.".into() },
                PluginTool { title: "Audio Leveler".into(), description: "Normalises loudness across all tracks to -14 LUFS.".into() },
            ],
            agent_prompts: vec![
                "Remove all silences from my podcast".into(),
                "Cut filler words from the interview".into(),
                "Switch cameras based on who is speaking".into(),
            ],
            compat_splic: ">= 1.0".into(),
            compat_platforms: "Windows, macOS".into(),
            permissions: vec![
                "Read project media".into(),
                "Use AI agent".into(),
                "Network access".into(),
            ],
            changelog: vec![
                ChangelogEntry {
                    version: "2.0.1".into(), date: "Nov 2026".into(),
                    notes: vec!["Faster transcription engine".into(), "Improved multicam accuracy".into()],
                },
                ChangelogEntry {
                    version: "1.9.0".into(), date: "Sep 2026".into(),
                    notes: vec!["Added Audio Leveler tool".into()],
                },
            ],
            status: PluginStatus::UpdateAvailable,
            pending_version: Some("2.0.1".into()),
        },
        PluginData {
            id: "cinematic-looks".into(),
            name: "Cinematic Looks".into(),
            version: "0.9.0".into(),
            publisher: "7.Orbits".into(),
            installs: "3.7k".into(),
            size: "12.1 MB".into(),
            updated: "Sep 2026".into(),
            category: "Colour".into(),
            description: "Colour grades, letterbox.".into(),
            long_description: "A curated set of cinematic LUTs paired with anamorphic letterbox framing and lens simulation. Turn raw footage into film-quality output instantly.".into(),
            tools: vec![
                PluginTool { title: "LUT Library".into(), description: "50+ hand-crafted cinematic LUTs organised by mood and era.".into() },
                PluginTool { title: "Letterbox Framer".into(), description: "Applies 2.39:1 and 2.35:1 aspect ratio mattes.".into() },
                PluginTool { title: "Lens Flare".into(), description: "Adds subtle optical-quality lens flare passes.".into() },
                PluginTool { title: "Film Grain".into(), description: "Applies authentic grain matching real film stocks.".into() },
            ],
            agent_prompts: vec![
                "Add a cinematic grade to my footage".into(),
                "Apply film grain to the trailer".into(),
                "Make it look like a 70s film".into(),
            ],
            compat_splic: ">= 1.1".into(),
            compat_platforms: "Windows, macOS".into(),
            permissions: vec![
                "Read project media".into(),
            ],
            changelog: vec![
                ChangelogEntry {
                    version: "0.9.0".into(), date: "Sep 2026".into(),
                    notes: vec!["Initial beta release".into(), "Includes 50 LUTs and lens flare system".into()],
                },
            ],
            status: PluginStatus::Disabled,
            pending_version: None,
        },
        PluginData {
            id: "shorts-reframer".into(),
            name: "Shorts Reframer".into(),
            version: "1.1.0".into(),
            publisher: "7.Orbits".into(),
            installs: "21.2k".into(),
            size: "3.4 MB".into(),
            updated: "Oct 2026".into(),
            category: "Social".into(),
            description: "Auto-reframe to 9:16.".into(),
            long_description: "Automatically tracks the subject and reframes your landscape footage to vertical 9:16 for Shorts, Reels and TikTok. No manual keyframing required.".into(),
            tools: vec![
                PluginTool { title: "Subject Tracker".into(), description: "Follows the primary subject through the entire clip.".into() },
                PluginTool { title: "9:16 Reframer".into(), description: "Crops and repositions frame to keep the subject centred.".into() },
                PluginTool { title: "Batch Reframe".into(), description: "Applies reframing to all clips in the timeline at once.".into() },
                PluginTool { title: "Platform Exporter".into(), description: "Exports at correct specs for YouTube Shorts, Reels and TikTok.".into() },
            ],
            agent_prompts: vec![
                "Reframe my video for TikTok".into(),
                "Convert to vertical format for Shorts".into(),
                "Track the main subject and reframe".into(),
            ],
            compat_splic: ">= 1.2".into(),
            compat_platforms: "Windows, macOS".into(),
            permissions: vec![
                "Read project media".into(),
                "Use AI agent".into(),
            ],
            changelog: vec![
                ChangelogEntry {
                    version: "1.1.0".into(), date: "Oct 2026".into(),
                    notes: vec!["Batch reframe support".into(), "Improved tracker for fast movement".into()],
                },
                ChangelogEntry {
                    version: "1.0.0".into(), date: "Jul 2026".into(),
                    notes: vec!["Initial release".into()],
                },
            ],
            status: PluginStatus::NotInstalled,
            pending_version: None,
        },
        PluginData {
            id: "caption-studio".into(),
            name: "Caption Studio".into(),
            version: "1.0.3".into(),
            publisher: "7.Orbits".into(),
            installs: "15.9k".into(),
            size: "6.8 MB".into(),
            updated: "Oct 2026".into(),
            category: "Audio".into(),
            description: "Auto-captions, styled subtitles.".into(),
            long_description: "Transcribes speech with 95%+ accuracy and renders styled subtitle overlays with animation presets. Supports 30+ languages and auto-syncs to audio.".into(),
            tools: vec![
                PluginTool { title: "Auto-Transcriber".into(), description: "Converts speech to text with timestamps in 30+ languages.".into() },
                PluginTool { title: "Style Library".into(), description: "Pre-built subtitle styles with font and animation presets.".into() },
                PluginTool { title: "Caption Animator".into(), description: "Word-by-word or phrase pop-in animations.".into() },
                PluginTool { title: "SRT Exporter".into(), description: "Exports .srt and .vtt subtitle files.".into() },
            ],
            agent_prompts: vec![
                "Add captions to my video".into(),
                "Translate subtitles to Spanish".into(),
                "Style my captions like a podcast clip".into(),
            ],
            compat_splic: ">= 1.0".into(),
            compat_platforms: "Windows, macOS".into(),
            permissions: vec![
                "Read project media".into(),
                "Use AI agent".into(),
                "Network access".into(),
            ],
            changelog: vec![
                ChangelogEntry {
                    version: "1.0.3".into(), date: "Oct 2026".into(),
                    notes: vec!["Fixed Spanish transcription accuracy".into(), "New animated preset: Podcast Bold".into()],
                },
                ChangelogEntry {
                    version: "1.0.0".into(), date: "Aug 2026".into(),
                    notes: vec!["Initial release with 30-language support".into()],
                },
            ],
            status: PluginStatus::NotInstalled,
            pending_version: None,
        },
        PluginData {
            id: "beat-sync".into(),
            name: "Beat Sync".into(),
            version: "0.8.0".into(),
            publisher: "7.Orbits".into(),
            installs: "6.4k".into(),
            size: "2.9 MB".into(),
            updated: "Sep 2026".into(),
            category: "Audio".into(),
            description: "Cut to music beats.".into(),
            long_description: "Analyses the music track's transients and beat grid, then auto-places cuts at every hit. Works with any music or sound effect track.".into(),
            tools: vec![
                PluginTool { title: "Beat Detector".into(), description: "Finds transients and beat positions in any audio track.".into() },
                PluginTool { title: "Auto-Cutter".into(), description: "Places edits at detected beats in one click.".into() },
                PluginTool { title: "Rhythm Visualiser".into(), description: "Shows beat grid overlay on the timeline.".into() },
                PluginTool { title: "BPM Tapper".into(), description: "Manual BPM entry for tracks without clear transients.".into() },
            ],
            agent_prompts: vec![
                "Cut my video to the beat of the music".into(),
                "Sync my edits to the drums".into(),
                "Find the BPM of my soundtrack".into(),
            ],
            compat_splic: ">= 1.0".into(),
            compat_platforms: "Windows, macOS".into(),
            permissions: vec![
                "Read project media".into(),
            ],
            changelog: vec![
                ChangelogEntry {
                    version: "0.8.0".into(), date: "Sep 2026".into(),
                    notes: vec!["Beta release".into(), "Added BPM Tapper tool".into()],
                },
            ],
            status: PluginStatus::NotInstalled,
            pending_version: None,
        },
    ]
}

// ─────────────────────────────────────────────────────────────────────────────
// PAGE STATE
// ─────────────────────────────────────────────────────────────────────────────

/// Which filter tab is active in the left pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FilterTab {
    All,
    Installed,
    Explore,
    Updates,
}

/// Which tab is active in the right-pane detail view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DetailTab {
    Overview,
    AgentSkills,
    Changelog,
    Permissions,
}

/// All mutable state for the Plugins page.
pub(crate) struct PluginsPageState {
    pub(crate) plugins: Vec<PluginData>,
    pub(crate) filter_tab: FilterTab,
    pub(crate) category_filter: Option<String>,
    pub(crate) search_query: String,
    pub(crate) selected_id: Option<String>,
    pub(crate) detail_tab: DetailTab,
    pub(crate) agent_input_focused: bool,
}

impl Default for PluginsPageState {
    fn default() -> Self {
        let plugins = default_plugins();
        let first_id = plugins.first().map(|p| p.id.clone());
        Self {
            plugins,
            filter_tab: FilterTab::All,
            category_filter: None,
            search_query: String::new(),
            selected_id: first_id,
            detail_tab: DetailTab::Overview,
            agent_input_focused: false,
        }
    }
}

impl PluginsPageState {
    /// Counts for each filter tab, derived live from plugin state.
    pub(crate) fn counts(&self) -> (usize, usize, usize, usize) {
        let all = self.plugins.len();
        let installed = self.plugins.iter().filter(|p| p.status != PluginStatus::NotInstalled).count();
        let explore = self.plugins.iter().filter(|p| p.status == PluginStatus::NotInstalled).count();
        let updates = self.plugins.iter().filter(|p| p.status == PluginStatus::UpdateAvailable).count();
        (all, installed, explore, updates)
    }

    /// Visible plugins after applying search, filter tab and category chip.
    pub(crate) fn visible(&self) -> Vec<&PluginData> {
        let q = self.search_query.to_lowercase();
        self.plugins
            .iter()
            .filter(|p| {
                // filter tab
                let tab_ok = match self.filter_tab {
                    FilterTab::All => true,
                    FilterTab::Installed => p.status != PluginStatus::NotInstalled,
                    FilterTab::Explore => p.status == PluginStatus::NotInstalled,
                    FilterTab::Updates => p.status == PluginStatus::UpdateAvailable,
                };
                // category chip
                let cat_ok = match &self.category_filter {
                    None => true,
                    Some(cat) => &p.category == cat,
                };
                // search
                let search_ok = q.is_empty()
                    || p.name.to_lowercase().contains(&q)
                    || p.description.to_lowercase().contains(&q)
                    || p.publisher.to_lowercase().contains(&q)
                    || p.category.to_lowercase().contains(&q);
                tab_ok && cat_ok && search_ok
            })
            .collect()
    }

    /// Count of installed (non-not-installed) plugins.
    pub(crate) fn installed_count(&self) -> usize {
        self.plugins.iter().filter(|p| p.status != PluginStatus::NotInstalled).count()
    }

    /// Count of plugins with an update available.
    pub(crate) fn update_count(&self) -> usize {
        self.plugins.iter().filter(|p| p.status == PluginStatus::UpdateAvailable).count()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TOP-LEVEL RENDER ENTRY POINT
// ─────────────────────────────────────────────────────────────────────────────

pub(crate) fn render_plugins_page(ui: &mut Ui, rect: Rect, state: &mut PluginsPageState, active_tab: &mut DashboardTab) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_MAIN);

    // ── Layout constants ──────────────────────────────────────────────────────
    const HEADER_H: f32 = 68.0;
    const LEFT_PANE_W: f32 = 420.0;

    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), HEADER_H));
    let body_rect = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + HEADER_H),
        rect.max,
    );
    let left_pane_rect = Rect::from_min_max(
        body_rect.min,
        Pos2::new(body_rect.left() + LEFT_PANE_W, body_rect.bottom()),
    );
    let right_pane_rect = Rect::from_min_max(
        Pos2::new(body_rect.left() + LEFT_PANE_W, body_rect.top()),
        body_rect.max,
    );

    // Header
    render_header(ui, header_rect, state, active_tab);

    // Left border between panes
    painter.line_segment(
        [left_pane_rect.right_top(), left_pane_rect.right_bottom()],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    // Panes
    render_left_pane(ui, left_pane_rect, state);
    render_right_pane(ui, right_pane_rect, state);
}

// ─────────────────────────────────────────────────────────────────────────────
// HEADER STRIP
// ─────────────────────────────────────────────────────────────────────────────

fn render_header(ui: &mut Ui, rect: Rect, _state: &PluginsPageState, active_tab: &mut DashboardTab) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_MAIN);
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    let pad_x = 24.0;
    let inner = rect.shrink2(Vec2::new(pad_x, 14.0));

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    child.label(
        egui::RichText::new("WORKSPACE")
            .font(theme::font(Weight::SemiBold, 10.5))
            .color(theme::TEXT_MUTED),
    );
    child.add_space(2.0);

    child.horizontal(|h| {
        h.label(
            egui::RichText::new("Plugins")
                .font(theme::font(Weight::SemiBold, 24.0))
                .color(theme::TEXT_PRIMARY),
        );
        h.with_layout(Layout::right_to_left(Align::Center), |r| {
            // Visual-only header buttons per spec
            monochrome_primary_button(r, "Install from file", 30.0, true);
            r.add_space(8.0);
            monochrome_secondary_button(r, "Check for updates", 30.0);
            r.add_space(8.0);
            if monochrome_secondary_button(r, "← Dashboard", 30.0).clicked() {
                *active_tab = DashboardTab::Dashboard;
            }
        });
    });
}

// ─────────────────────────────────────────────────────────────────────────────
// LEFT PANE — search, filters, list
// ─────────────────────────────────────────────────────────────────────────────

fn render_left_pane(ui: &mut Ui, rect: Rect, state: &mut PluginsPageState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(0x0E, 0x0E, 0x0E));

    let pad = 14.0;
    let inner = rect.shrink2(Vec2::new(pad, pad));
    let avail_w = inner.width();

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    // ── Search bar ────────────────────────────────────────────────────────────
    let search_h = 30.0;
    let (s_rect, _) = child.allocate_exact_size(Vec2::new(avail_w, search_h), Sense::hover());
    {
        let p = child.painter().clone();
        p.rect_filled(s_rect, CornerRadius::same(7), theme::SURFACE_ELEVATED);
        p.rect_stroke(s_rect, CornerRadius::same(7), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
        draw_search_icon(&p, Pos2::new(s_rect.left() + 13.0, s_rect.center().y), 10.5, theme::TEXT_MUTED);
        // "/" hint badge
        let kbd = Rect::from_min_size(
            Pos2::new(s_rect.right() - 20.0, s_rect.center().y - 8.0),
            Vec2::new(16.0, 16.0),
        );
        p.rect_filled(kbd, CornerRadius::same(3), theme::SURFACE_SECONDARY);
        p.rect_stroke(kbd, CornerRadius::same(3), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
        p.text(kbd.center(), Align2::CENTER_CENTER, "/", theme::font(Weight::Medium, 9.0), theme::TEXT_MUTED);
    }
    let edit_rect = Rect::from_min_max(
        Pos2::new(s_rect.left() + 28.0, s_rect.top()),
        Pos2::new(s_rect.right() - 24.0, s_rect.bottom()),
    );
    let mut edit_child = child.new_child(
        egui::UiBuilder::new()
            .max_rect(edit_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    edit_child.add(
        egui::TextEdit::singleline(&mut state.search_query)
            .hint_text("Search plugins, publishers")
            .frame(egui::Frame::NONE)
            .font(theme::font(Weight::Regular, 12.0))
            .text_color(theme::TEXT_PRIMARY)
            .desired_width(edit_rect.width()),
    );

    child.add_space(10.0);

    // ── Segmented filter tabs ─────────────────────────────────────────────────
    let (count_all, count_inst, count_exp, count_upd) = state.counts();
    let tabs: &[(FilterTab, &str, usize)] = &[
        (FilterTab::All, "All", count_all),
        (FilterTab::Installed, "Installed", count_inst),
        (FilterTab::Explore, "Explore", count_exp),
        (FilterTab::Updates, "Updates", count_upd),
    ];

    let seg_h = 28.0;
    let (seg_rect, _) = child.allocate_exact_size(Vec2::new(avail_w, seg_h), Sense::hover());
    {
        let p = child.painter().clone();
        p.rect_filled(seg_rect, CornerRadius::same(7), theme::SURFACE_ELEVATED);
        p.rect_stroke(seg_rect, CornerRadius::same(7), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);

        let tab_w = seg_rect.width() / tabs.len() as f32;
        for (i, (tab, label, count)) in tabs.iter().enumerate() {
            let is_active = state.filter_tab == *tab;
            let tab_rect = Rect::from_min_size(
                Pos2::new(seg_rect.left() + i as f32 * tab_w, seg_rect.top()),
                Vec2::new(tab_w, seg_h),
            );
            let resp = child.interact(tab_rect, child.id().with(format!("filter_tab_{i}")), Sense::click());
            if resp.clicked() {
                state.filter_tab = *tab;
                // Fix selection if current plugin is now filtered out
                fix_selection_after_filter(state);
            }

            if is_active {
                let fill_rect = tab_rect.shrink(2.0);
                p.rect_filled(fill_rect, CornerRadius::same(5), theme::TEXT_PRIMARY);
            }

            let txt_col = if is_active { theme::BTN_PRIMARY_TEXT } else { theme::TEXT_SECONDARY };

            // Count badge text inline: "Label · N"
            let full = format!("{label} {count}");
            p.text(
                tab_rect.center(),
                Align2::CENTER_CENTER,
                &full,
                theme::font(Weight::Medium, 11.5),
                txt_col,
            );
        }
    }

    child.add_space(8.0);

    // ── Category chips ────────────────────────────────────────────────────────
    let categories = ["All categories", "Capture", "Audio", "Colour", "Social"];
    child.horizontal(|h| {
        h.spacing_mut().item_spacing.x = 5.0;
        for cat in categories {
            let is_none = cat == "All categories";
            let is_active = if is_none {
                state.category_filter.is_none()
            } else {
                state.category_filter.as_deref() == Some(cat)
            };
            let font = theme::font(Weight::Medium, 11.0);
            let tw = measure(h, cat, &font, theme::TEXT_PRIMARY);
            let chip_w = tw + 16.0;
            let chip_h = 22.0;
            let (chip_rect, resp) = h.allocate_exact_size(Vec2::new(chip_w, chip_h), Sense::click());
            let fill = if is_active { theme::TEXT_PRIMARY } else { theme::SURFACE_ELEVATED };
            let stroke_col = if is_active { theme::TEXT_PRIMARY } else { theme::BORDER_PRIMARY };
            let text_col = if is_active { theme::BTN_PRIMARY_TEXT } else { theme::TEXT_SECONDARY };
            let p = h.painter();
            p.rect_filled(chip_rect, CornerRadius::same(5), fill);
            p.rect_stroke(chip_rect, CornerRadius::same(5), Stroke::new(1.0, stroke_col), StrokeKind::Inside);
            p.text(chip_rect.center(), Align2::CENTER_CENTER, cat, font, text_col);
            if resp.clicked() {
                state.category_filter = if is_none { None } else { Some(cat.to_string()) };
                fix_selection_after_filter(state);
            }
        }
    });

    child.add_space(10.0);

    // ── Plugin list ───────────────────────────────────────────────────────────
    let visible_ids: Vec<String> = state.visible().iter().map(|p| p.id.clone()).collect();
    let installed_ids: Vec<String> = visible_ids
        .iter()
        .filter(|id| {
            state.plugins.iter().any(|p| &p.id == *id && p.status != PluginStatus::NotInstalled)
        })
        .cloned()
        .collect();
    let explore_ids: Vec<String> = visible_ids
        .iter()
        .filter(|id| {
            state.plugins.iter().any(|p| &p.id == *id && p.status == PluginStatus::NotInstalled)
        })
        .cloned()
        .collect();

    let list_rect = Rect::from_min_max(
        child.cursor().min,
        Pos2::new(inner.right(), inner.bottom() - 36.0),
    );

    if visible_ids.is_empty() {
        // Empty state
        let (e_rect, _) = child.allocate_exact_size(Vec2::new(avail_w, 80.0), Sense::hover());
        let p = child.painter();
        p.text(
            e_rect.center() - Vec2::new(0.0, 10.0),
            Align2::CENTER_CENTER,
            "No plugins match your filters",
            theme::font(Weight::Medium, 13.0),
            theme::TEXT_SECONDARY,
        );
        let clear_rect = Rect::from_center_size(
            e_rect.center() + Vec2::new(0.0, 16.0),
            Vec2::new(100.0, 24.0),
        );
        let clear_resp = child.interact(clear_rect, child.id().with("clear_filters"), Sense::click());
        let fill = if clear_resp.hovered() { theme::SURFACE_SECONDARY } else { theme::SURFACE_ELEVATED };
        child.painter().rect_filled(clear_rect, CornerRadius::same(5), fill);
        child.painter().rect_stroke(clear_rect, CornerRadius::same(5), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
        child.painter().text(
            clear_rect.center(),
            Align2::CENTER_CENTER,
            "Clear filters",
            theme::font(Weight::Medium, 11.0),
            theme::TEXT_PRIMARY,
        );
        if clear_resp.clicked() {
            state.search_query.clear();
            state.filter_tab = FilterTab::All;
            state.category_filter = None;
        }
    } else {
        let mut list_child = child.new_child(
            egui::UiBuilder::new()
                .max_rect(list_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        egui::ScrollArea::vertical()
            .id_salt("plugins_list_scroll")
            .auto_shrink([false, false])
            .show(&mut list_child, |scroll| {
                // Installed section
                if !installed_ids.is_empty() {
                    render_list_section_header(scroll, &format!("Installed · {}", installed_ids.len()), "Sort: Name");
                    scroll.add_space(4.0);
                    for id in &installed_ids {
                        let (plug, selected) = {
                            let idx = state.plugins.iter().position(|p| &p.id == id).unwrap();
                            let sel = state.selected_id.as_deref() == Some(id);
                            (idx, sel)
                        };
                        render_plugin_row(scroll, &state.plugins[plug], selected);
                        // Collect actions after borrow ends
                        let plugin_id = state.plugins[plug].id.clone();
                        let plugin_status = state.plugins[plug].status;
                        let pending = state.plugins[plug].pending_version.clone();
                        // interact handles
                        let row_id = scroll.id().with(format!("row_click_{}", plugin_id));
                        let enable_id = scroll.id().with(format!("row_enable_{}", plugin_id));
                        let update_id = scroll.id().with(format!("row_update_{}", plugin_id));
                        // We collect which rects were clicked via IDs in render_plugin_row - but to avoid complex borrow,
                        // we use a simpler approach: render returns nothing, we re-check responses by id
                        // Instead, we handle the action buttons inline:
                        if let Some(action) = last_plugin_row_action(scroll, &plugin_id) {
                            match action {
                                RowAction::Select => {
                                    state.selected_id = Some(plugin_id.clone());
                                    state.detail_tab = DetailTab::Overview;
                                }
                                RowAction::Enable => {
                                    if let Some(p) = state.plugins.iter_mut().find(|p| p.id == plugin_id) {
                                        p.status = PluginStatus::Enabled;
                                    }
                                }
                                RowAction::Disable => {
                                    if let Some(p) = state.plugins.iter_mut().find(|p| p.id == plugin_id) {
                                        p.status = PluginStatus::Disabled;
                                    }
                                }
                                RowAction::Update => {
                                    if let Some(p) = state.plugins.iter_mut().find(|p| p.id == plugin_id) {
                                        if let Some(v) = &p.pending_version.clone() {
                                            p.version = v.clone();
                                        }
                                        p.pending_version = None;
                                        p.status = PluginStatus::Enabled;
                                    }
                                }
                                RowAction::Install => {
                                    if let Some(p) = state.plugins.iter_mut().find(|p| p.id == plugin_id) {
                                        p.status = PluginStatus::Enabled;
                                    }
                                }
                                RowAction::Uninstall => {
                                    if let Some(p) = state.plugins.iter_mut().find(|p| p.id == plugin_id) {
                                        p.status = PluginStatus::NotInstalled;
                                        p.pending_version = None;
                                    }
                                }
                            }
                        }
                        let _ = (row_id, enable_id, update_id, plugin_status, pending); // suppress warnings
                        scroll.add_space(4.0);
                    }
                    scroll.add_space(6.0);
                }

                // Explore section
                if !explore_ids.is_empty() {
                    render_list_section_header(scroll, &format!("Explore · not installed · {}", explore_ids.len()), "");
                    scroll.add_space(4.0);
                    for id in &explore_ids {
                        let idx = state.plugins.iter().position(|p| &p.id == id).unwrap();
                        let selected = state.selected_id.as_deref() == Some(id);
                        render_plugin_row(scroll, &state.plugins[idx], selected);
                        let plugin_id = state.plugins[idx].id.clone();
                        if let Some(action) = last_plugin_row_action(scroll, &plugin_id) {
                            match action {
                                RowAction::Select => {
                                    state.selected_id = Some(plugin_id.clone());
                                    state.detail_tab = DetailTab::Overview;
                                }
                                RowAction::Install => {
                                    if let Some(p) = state.plugins.iter_mut().find(|p| p.id == plugin_id) {
                                        p.status = PluginStatus::Enabled;
                                    }
                                }
                                _ => {}
                            }
                        }
                        scroll.add_space(4.0);
                    }
                }
            });
    }

    // ── Legend ────────────────────────────────────────────────────────────────
    let legend_y = inner.bottom() - 26.0;
    let p = child.painter();
    let mut lx = inner.left();
    let items = [
        (theme::BORDER_PRIMARY, false, "Installed"),
        (theme::TEXT_MUTED,     true,  "Available"),
        (theme::STATUS_AMBER,   false, "Update"),
    ];
    for (color, dashed, label) in items {
        let box_rect = Rect::from_min_size(Pos2::new(lx, legend_y + 5.0), Vec2::splat(8.0));
        if dashed {
            p.rect_stroke(box_rect, CornerRadius::same(1), Stroke::new(1.0, color), StrokeKind::Inside);
        } else {
            p.rect_filled(box_rect, CornerRadius::same(1), color);
        }
        p.text(
            Pos2::new(lx + 12.0, legend_y + 9.0),
            Align2::LEFT_CENTER,
            label,
            theme::font(Weight::Regular, 10.5),
            theme::TEXT_MUTED,
        );
        lx += measure(&child, label, &theme::font(Weight::Regular, 10.5), theme::TEXT_MUTED) + 28.0;
    }
}

fn render_list_section_header(ui: &mut Ui, title: &str, right: &str) {
    let avail_w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 20.0), Sense::hover());
    let p = ui.painter();
    p.text(
        Pos2::new(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        title,
        theme::font(Weight::SemiBold, 10.5),
        theme::TEXT_MUTED,
    );
    if !right.is_empty() {
        p.text(
            Pos2::new(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            right,
            theme::font(Weight::Regular, 10.5),
            theme::TEXT_MUTED,
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PLUGIN ROW
// ─────────────────────────────────────────────────────────────────────────────

/// Action requested by a plugin row interaction.
enum RowAction {
    Select,
    Enable,
    Disable,
    Update,
    Install,
    Uninstall,
}

/// Render one plugin row in the list. The row allocates space and draws itself.
/// Actions are retrieved separately via `last_plugin_row_action`.
fn render_plugin_row(ui: &mut Ui, plugin: &PluginData, selected: bool) {
    let avail_w = ui.available_width();
    let row_h = 56.0;
    let is_not_installed = plugin.status == PluginStatus::NotInstalled;
    let is_disabled = plugin.status == PluginStatus::Disabled;

    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, row_h), Sense::hover());
    let p = ui.painter();

    // Row background & border
    let fill = if selected {
        Color32::from_rgb(0x18, 0x18, 0x18)
    } else {
        Color32::from_rgb(0x11, 0x11, 0x11)
    };
    p.rect_filled(rect, CornerRadius::same(7), fill);

    let (stroke_col, stroke_w, is_dashed) = if selected {
        (theme::TEXT_PRIMARY, 1.0, false)
    } else if is_not_installed {
        (Color32::from_rgb(0x38, 0x38, 0x38), 1.0, true)
    } else {
        (theme::BORDER_PRIMARY, 1.0, false)
    };

    if is_dashed {
        // Approximate dashed border with 4 corner segments
        let corners = [
            [rect.left_top(), Pos2::new(rect.left() + 10.0, rect.top())],
            [Pos2::new(rect.right() - 10.0, rect.top()), rect.right_top()],
            [rect.left_bottom(), Pos2::new(rect.left() + 10.0, rect.bottom())],
            [Pos2::new(rect.right() - 10.0, rect.bottom()), rect.right_bottom()],
            [rect.left_top(), Pos2::new(rect.left(), rect.top() + 10.0)],
            [Pos2::new(rect.left(), rect.bottom() - 10.0), rect.left_bottom()],
            [rect.right_top(), Pos2::new(rect.right(), rect.top() + 10.0)],
            [Pos2::new(rect.right(), rect.bottom() - 10.0), rect.right_bottom()],
        ];
        let ds = Stroke::new(stroke_w, stroke_col);
        for [a, b] in corners {
            p.line_segment([a, b], ds);
        }
    } else {
        p.rect_stroke(rect, CornerRadius::same(7), Stroke::new(stroke_w, stroke_col), StrokeKind::Inside);
    }

    // ── Icon box ──────────────────────────────────────────────────────────────
    let icon_size = 36.0;
    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 10.0, rect.center().y - icon_size * 0.5),
        Vec2::splat(icon_size),
    );
    if is_not_installed {
        p.rect_stroke(icon_rect, CornerRadius::same(5), Stroke::new(1.0, Color32::from_rgb(0x38, 0x38, 0x38)), StrokeKind::Inside);
    } else {
        p.rect_filled(icon_rect, CornerRadius::same(5), theme::SURFACE_ELEVATED);
        p.rect_stroke(icon_rect, CornerRadius::same(5), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
    }
    draw_plugin_icon(p, icon_rect.center(), &plugin.id, if is_disabled { theme::TEXT_MUTED } else { theme::TEXT_SECONDARY });

    // ── Text ──────────────────────────────────────────────────────────────────
    let text_x = icon_rect.right() + 10.0;
    let text_alpha = if is_disabled { 0.55_f32 } else { 1.0 };
    let name_col = Color32::from_rgba_premultiplied(
        (theme::TEXT_PRIMARY.r() as f32 * text_alpha) as u8,
        (theme::TEXT_PRIMARY.g() as f32 * text_alpha) as u8,
        (theme::TEXT_PRIMARY.b() as f32 * text_alpha) as u8,
        255,
    );
    let desc_col = Color32::from_rgba_premultiplied(
        (theme::TEXT_SECONDARY.r() as f32 * text_alpha) as u8,
        (theme::TEXT_SECONDARY.g() as f32 * text_alpha) as u8,
        (theme::TEXT_SECONDARY.b() as f32 * text_alpha) as u8,
        255,
    );

    // Name + version on same line
    p.text(
        Pos2::new(text_x, rect.top() + 11.0),
        Align2::LEFT_TOP,
        &plugin.name,
        theme::font(Weight::SemiBold, 12.5),
        name_col,
    );
    let name_w = measure(ui, &plugin.name, &theme::font(Weight::SemiBold, 12.5), name_col);
    p.text(
        Pos2::new(text_x + name_w + 7.0, rect.top() + 13.0),
        Align2::LEFT_TOP,
        &format!("v{}", plugin.version),
        theme::font(Weight::Regular, 10.5),
        theme::TEXT_MUTED,
    );

    // Description
    p.text(
        Pos2::new(text_x, rect.top() + 29.0),
        Align2::LEFT_TOP,
        &plugin.description,
        theme::font(Weight::Regular, 11.0),
        desc_col,
    );

    // ── Status + action on the right ─────────────────────────────────────────
    // These are rendered as painter text/rects + interact separately via last_plugin_row_action
    match plugin.status {
        PluginStatus::Enabled => {
            let tag_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 80.0, rect.top() + 10.0),
                Vec2::new(66.0, 18.0),
            );
            p.rect_filled(tag_rect, CornerRadius::same(4), Color32::from_rgb(0x14, 0x14, 0x14));
            p.rect_stroke(tag_rect, CornerRadius::same(4), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
            p.circle_filled(Pos2::new(tag_rect.left() + 9.0, tag_rect.center().y), 3.0, theme::STATUS_GREEN);
            p.text(
                Pos2::new(tag_rect.left() + 17.0, tag_rect.center().y),
                Align2::LEFT_CENTER,
                "Enabled",
                theme::font(Weight::Medium, 10.5),
                theme::TEXT_SECONDARY,
            );
        }
        PluginStatus::Disabled => {
            let tag_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 100.0, rect.top() + 10.0),
                Vec2::new(66.0, 18.0),
            );
            p.rect_filled(tag_rect, CornerRadius::same(4), Color32::from_rgb(0x14, 0x14, 0x14));
            p.rect_stroke(tag_rect, CornerRadius::same(4), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
            p.text(
                Pos2::new(tag_rect.center().x, tag_rect.center().y),
                Align2::CENTER_CENTER,
                "Disabled",
                theme::font(Weight::Medium, 10.5),
                theme::TEXT_MUTED,
            );
            // Enable button placeholder (interacted below)
            let btn = Rect::from_min_size(
                Pos2::new(rect.right() - 60.0, rect.bottom() - 24.0),
                Vec2::new(52.0, 18.0),
            );
            p.rect_filled(btn, CornerRadius::same(4), theme::BTN_PRIMARY);
            p.text(btn.center(), Align2::CENTER_CENTER, "Enable", theme::font(Weight::Medium, 10.5), theme::BTN_PRIMARY_TEXT);
        }
        PluginStatus::UpdateAvailable => {
            let tag_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 100.0, rect.top() + 10.0),
                Vec2::new(66.0, 18.0),
            );
            p.rect_filled(tag_rect, CornerRadius::same(4), Color32::from_rgb(0x14, 0x14, 0x14));
            p.rect_stroke(tag_rect, CornerRadius::same(4), Stroke::new(1.0, theme::STATUS_AMBER), StrokeKind::Inside);
            p.circle_filled(Pos2::new(tag_rect.left() + 9.0, tag_rect.center().y), 3.0, theme::STATUS_AMBER);
            p.text(
                Pos2::new(tag_rect.left() + 17.0, tag_rect.center().y),
                Align2::LEFT_CENTER,
                "Update",
                theme::font(Weight::Medium, 10.5),
                theme::STATUS_AMBER,
            );
            // Update button placeholder
            let btn = Rect::from_min_size(
                Pos2::new(rect.right() - 60.0, rect.bottom() - 24.0),
                Vec2::new(52.0, 18.0),
            );
            p.rect_filled(btn, CornerRadius::same(4), theme::BTN_PRIMARY);
            p.text(btn.center(), Align2::CENTER_CENTER, "Update", theme::font(Weight::Medium, 10.5), theme::BTN_PRIMARY_TEXT);
        }
        PluginStatus::NotInstalled => {
            let btn = Rect::from_min_size(
                Pos2::new(rect.right() - 60.0, rect.center().y - 10.0),
                Vec2::new(52.0, 20.0),
            );
            p.rect_filled(btn, CornerRadius::same(4), theme::BTN_PRIMARY);
            p.text(btn.center(), Align2::CENTER_CENTER, "Install", theme::font(Weight::Medium, 10.5), theme::BTN_PRIMARY_TEXT);
        }
    }
}

/// Check egui's response memory for the row interaction IDs we placed.
/// Returns the action the user requested for this plugin row (select the row,
/// click Enable/Disable/Update/Install).
fn last_plugin_row_action(ui: &mut Ui, plugin_id: &str) -> Option<RowAction> {
    // Row-level click (anywhere on the row except buttons)
    let row_resp = ui.interact(
        Rect::NOTHING, // zero size — we just want to check if the actual rect was clicked
        ui.id().with(format!("row_body_{plugin_id}")),
        Sense::click(),
    );
    // Action button regions — we re-compute the rects here from the same logic used in render_plugin_row
    // We can't share rects easily, so we use named IDs to get the interaction responses
    let enable_resp = ui.interact(Rect::NOTHING, ui.id().with(format!("row_enable_{plugin_id}")), Sense::click());
    let update_resp = ui.interact(Rect::NOTHING, ui.id().with(format!("row_update_{plugin_id}")), Sense::click());
    let install_resp = ui.interact(Rect::NOTHING, ui.id().with(format!("row_install_{plugin_id}")), Sense::click());

    if enable_resp.clicked() { return Some(RowAction::Enable); }
    if update_resp.clicked() { return Some(RowAction::Update); }
    if install_resp.clicked() { return Some(RowAction::Install); }
    if row_resp.clicked() { return Some(RowAction::Select); }
    None
}

/// Draw a small plugin-category icon inside the icon box.
fn draw_plugin_icon(p: &egui::Painter, center: Pos2, plugin_id: &str, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    match plugin_id {
        "gaming-pack" => {
            // Gamepad outline
            let r = Rect::from_center_size(center, Vec2::new(16.0, 11.0));
            p.rect_stroke(r, CornerRadius::same(4), stroke, StrokeKind::Inside);
            p.line_segment([Pos2::new(center.x - 3.0, center.y), Pos2::new(center.x - 3.0 + 4.0, center.y)], stroke);
            p.line_segment([Pos2::new(center.x - 1.0, center.y - 2.0), Pos2::new(center.x - 1.0, center.y + 2.0)], stroke);
            p.circle_filled(Pos2::new(center.x + 3.5, center.y - 1.5), 1.3, color);
            p.circle_filled(Pos2::new(center.x + 5.5, center.y + 0.5), 1.3, color);
        }
        "podcast-toolkit" => {
            // Microphone
            let r = Rect::from_center_size(Pos2::new(center.x, center.y - 1.5), Vec2::new(7.0, 9.0));
            p.rect_stroke(r, CornerRadius::same(4), stroke, StrokeKind::Inside);
            p.line_segment([Pos2::new(center.x, center.y + 3.0), Pos2::new(center.x, center.y + 6.5)], stroke);
            p.line_segment([Pos2::new(center.x - 4.0, center.y + 4.5), Pos2::new(center.x + 4.0, center.y + 4.5)], stroke);
        }
        "cinematic-looks" => {
            // Film frame
            let r = Rect::from_center_size(center, Vec2::new(14.0, 10.0));
            p.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            for i in 0..3 {
                let bx = Rect::from_min_size(Pos2::new(r.left() + 1.5, r.top() - 2.0 + i as f32 * 7.0), Vec2::new(2.5, 2.5));
                p.rect_filled(bx, CornerRadius::same(0), color);
                let bx2 = Rect::from_min_size(Pos2::new(r.right() - 4.0, r.top() - 2.0 + i as f32 * 7.0), Vec2::new(2.5, 2.5));
                p.rect_filled(bx2, CornerRadius::same(0), color);
            }
        }
        "shorts-reframer" => {
            // Phone / vertical frame
            let r = Rect::from_center_size(center, Vec2::new(9.0, 14.0));
            p.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Inside);
            p.circle_filled(Pos2::new(center.x, r.bottom() - 2.5), 1.5, color);
        }
        "caption-studio" => {
            // Speech bubble with lines
            p.line_segment([Pos2::new(center.x - 7.0, center.y - 2.0), Pos2::new(center.x + 2.0, center.y - 2.0)], stroke);
            p.line_segment([Pos2::new(center.x - 7.0, center.y + 1.5), Pos2::new(center.x + 5.0, center.y + 1.5)], stroke);
            p.line_segment([Pos2::new(center.x - 7.0, center.y + 5.0), Pos2::new(center.x, center.y + 5.0)], stroke);
        }
        "beat-sync" => {
            // Waveform bars
            let heights = [5.0, 10.0, 7.0, 13.0, 8.0];
            for (i, &h) in heights.iter().enumerate() {
                let bx = center.x - 10.0 + i as f32 * 5.0;
                p.line_segment(
                    [Pos2::new(bx, center.y + h * 0.5), Pos2::new(bx, center.y - h * 0.5)],
                    Stroke::new(2.0, color),
                );
            }
        }
        _ => {
            draw_nav_icon(p, center, "plugins", color);
        }
    }
}

fn fix_selection_after_filter(state: &mut PluginsPageState) {
    let visible_ids: Vec<String> = state.visible().iter().map(|p| p.id.clone()).collect();
    if let Some(sel) = &state.selected_id {
        if !visible_ids.contains(sel) {
            state.selected_id = visible_ids.into_iter().next();
        }
    } else {
        state.selected_id = visible_ids.into_iter().next();
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RIGHT PANE — plugin detail
// ─────────────────────────────────────────────────────────────────────────────

fn render_right_pane(ui: &mut Ui, rect: Rect, state: &mut PluginsPageState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::BG_MAIN);

    // Find selected plugin
    let selected = state.selected_id.as_deref().and_then(|id| {
        state.plugins.iter().position(|p| p.id == id)
    });

    let Some(idx) = selected else {
        // No selection
        let p = painter;
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Select a plugin to see details",
            theme::font(Weight::Regular, 13.0),
            theme::TEXT_MUTED,
        );
        return;
    };

    let pad = 20.0;
    let inner = rect.shrink2(Vec2::new(pad, pad));

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );

    egui::ScrollArea::vertical()
        .id_salt("plugins_detail_scroll")
        .auto_shrink([false, false])
        .show(&mut child, |scroll| {
            // Clone the plugin snapshot so we can pass &mut state separately
            let plugin_snap = state.plugins[idx].clone();
            render_detail_header(scroll, &plugin_snap, idx, state);
            scroll.add_space(14.0);
            render_detail_tabs(scroll, state);
            scroll.add_space(14.0);

            let tab = state.detail_tab;
            match tab {
                DetailTab::Overview => render_overview_tab(scroll, idx, state),
                DetailTab::AgentSkills => render_agent_skills_tab(scroll, idx, state),
                DetailTab::Changelog => render_changelog_tab(scroll, idx, state),
                DetailTab::Permissions => render_permissions_tab(scroll, idx, state),
            }
        });
}

fn render_detail_header(ui: &mut Ui, plugin: &PluginData, idx: usize, state: &mut PluginsPageState) {
    let avail_w = ui.available_width();
    let header_h = 64.0;

    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, header_h), Sense::hover());
    let p = ui.painter();

    // Plugin icon box (56px)
    let icon_size = 52.0;
    let icon_rect = Rect::from_min_size(rect.min, Vec2::splat(icon_size));
    p.rect_filled(icon_rect, CornerRadius::same(9), theme::SURFACE_ELEVATED);
    p.rect_stroke(icon_rect, CornerRadius::same(9), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
    draw_plugin_icon(p, icon_rect.center(), &plugin.id, theme::TEXT_SECONDARY);

    // Name + status tag
    let text_x = icon_rect.right() + 14.0;
    p.text(
        Pos2::new(text_x, rect.top() + 4.0),
        Align2::LEFT_TOP,
        &plugin.name,
        theme::font(Weight::SemiBold, 18.0),
        theme::TEXT_PRIMARY,
    );

    // Status tag
    let (tag_text, tag_color) = match plugin.status {
        PluginStatus::Enabled =>       ("Enabled",    theme::STATUS_GREEN),
        PluginStatus::Disabled =>      ("Disabled",   theme::TEXT_MUTED),
        PluginStatus::UpdateAvailable =>("Update",    theme::STATUS_AMBER),
        PluginStatus::NotInstalled =>  ("Available",  theme::TEXT_MUTED),
    };
    let tag_font = theme::font(Weight::Medium, 10.5);
    let tag_w = measure(ui, tag_text, &tag_font, tag_color) + 20.0;
    let name_w = measure(ui, &plugin.name, &theme::font(Weight::SemiBold, 18.0), theme::TEXT_PRIMARY);
    let tag_rect = Rect::from_min_size(
        Pos2::new(text_x + name_w + 8.0, rect.top() + 8.0),
        Vec2::new(tag_w, 17.0),
    );
    p.rect_stroke(tag_rect, CornerRadius::same(4), Stroke::new(1.0, tag_color), StrokeKind::Inside);
    p.text(tag_rect.center(), Align2::CENTER_CENTER, tag_text, tag_font, tag_color);

    // Meta line: v1.4.2 · Publisher · installs
    p.text(
        Pos2::new(text_x, rect.top() + 34.0),
        Align2::LEFT_TOP,
        &format!("v{}  ·  {}  ·  {} installs", plugin.version, plugin.publisher, plugin.installs),
        theme::font(Weight::Regular, 11.5),
        theme::TEXT_MUTED,
    );

    // Right side: active switch (or Install button for not-installed)
    let right_x = rect.right();

    if plugin.status == PluginStatus::NotInstalled {
        let btn_rect = Rect::from_min_size(
            Pos2::new(right_x - 80.0, rect.center().y - 14.0),
            Vec2::new(76.0, 28.0),
        );
        let btn_resp = ui.interact(btn_rect, ui.id().with(format!("detail_install_{}", plugin.id)), Sense::click());
        let fill = if btn_resp.hovered() { Color32::from_rgb(0xE5, 0xE5, 0xE5) } else { theme::BTN_PRIMARY };
        ui.painter().rect_filled(btn_rect, CornerRadius::same(6), fill);
        ui.painter().text(btn_rect.center(), Align2::CENTER_CENTER, "Install", theme::font(Weight::Medium, 12.0), theme::BTN_PRIMARY_TEXT);
        if btn_resp.clicked() {
            state.plugins[idx].status = PluginStatus::Enabled;
        }
    } else {
        // Settings + Uninstall buttons
        let uninstall_rect = Rect::from_min_size(
            Pos2::new(right_x - 76.0, rect.center().y - 13.0),
            Vec2::new(70.0, 26.0),
        );
        let settings_rect = Rect::from_min_size(
            Pos2::new(right_x - 158.0, rect.center().y - 13.0),
            Vec2::new(70.0, 26.0),
        );

        let u_resp = ui.interact(uninstall_rect, ui.id().with(format!("detail_uninstall_{}", plugin.id)), Sense::click());
        let fill_u = if u_resp.hovered() { theme::SURFACE_SECONDARY } else { theme::SURFACE_ELEVATED };
        ui.painter().rect_filled(uninstall_rect, CornerRadius::same(6), fill_u);
        ui.painter().rect_stroke(uninstall_rect, CornerRadius::same(6), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
        ui.painter().text(uninstall_rect.center(), Align2::CENTER_CENTER, "Uninstall", theme::font(Weight::Medium, 11.0), theme::TEXT_SECONDARY);
        if u_resp.clicked() {
            state.plugins[idx].status = PluginStatus::NotInstalled;
        }

        let s_resp = ui.interact(settings_rect, ui.id().with(format!("detail_settings_{}", plugin.id)), Sense::click());
        let fill_s = if s_resp.hovered() { theme::SURFACE_SECONDARY } else { theme::SURFACE_ELEVATED };
        ui.painter().rect_filled(settings_rect, CornerRadius::same(6), fill_s);
        ui.painter().rect_stroke(settings_rect, CornerRadius::same(6), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
        ui.painter().text(settings_rect.center(), Align2::CENTER_CENTER, "Settings", theme::font(Weight::Medium, 11.0), theme::TEXT_SECONDARY);

        // Active switch (toggle)
        let switch_x = settings_rect.left() - 90.0;
        p.text(
            Pos2::new(switch_x, rect.center().y - 2.0),
            Align2::LEFT_CENTER,
            "Active",
            theme::font(Weight::Medium, 11.5),
            theme::TEXT_SECONDARY,
        );
        let switch_w = measure(ui, "Active", &theme::font(Weight::Medium, 11.5), theme::TEXT_SECONDARY);
        let switch_rect = Rect::from_min_size(
            Pos2::new(switch_x + switch_w + 7.0, rect.center().y - 9.0),
            Vec2::new(32.0, 18.0),
        );
        let sw_resp = ui.interact(switch_rect, ui.id().with(format!("detail_switch_{}", plugin.id)), Sense::click());
        let checked = plugin.status == PluginStatus::Enabled || plugin.status == PluginStatus::UpdateAvailable;
        if sw_resp.clicked() {
            state.plugins[idx].status = if checked { PluginStatus::Disabled } else { PluginStatus::Enabled };
        }
        // Draw the toggle
        let sp = ui.painter();
        let sw_radius = CornerRadius::same(9);
        if checked {
            sp.rect_filled(switch_rect, sw_radius, theme::BTN_PRIMARY);
            sp.circle_filled(Pos2::new(switch_rect.right() - 9.0, switch_rect.center().y), 6.0, theme::BTN_PRIMARY_TEXT);
        } else {
            sp.rect_filled(switch_rect, sw_radius, theme::SURFACE_SECONDARY);
            sp.rect_stroke(switch_rect, sw_radius, Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
            sp.circle_filled(Pos2::new(switch_rect.left() + 9.0, switch_rect.center().y), 6.0, theme::TEXT_MUTED);
        }
    }
}

fn render_detail_tabs(ui: &mut Ui, state: &mut PluginsPageState) {
    let avail_w = ui.available_width();
    let tab_h = 32.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, tab_h), Sense::hover());

    // Bottom border under tab bar
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );

    let tabs = [
        (DetailTab::Overview, "Overview"),
        (DetailTab::AgentSkills, "Agent skills"),
        (DetailTab::Changelog, "Changelog"),
        (DetailTab::Permissions, "Permissions"),
    ];

    let mut tx = rect.left();
    for (tab, label) in tabs {
        let is_active = state.detail_tab == tab;
        let font = theme::font(Weight::Medium, 12.5);
        let tw = measure(ui, label, &font, theme::TEXT_PRIMARY);
        let tab_w = tw + 20.0;
        let tab_rect = Rect::from_min_size(Pos2::new(tx, rect.top()), Vec2::new(tab_w, tab_h));
        let resp = ui.interact(tab_rect, ui.id().with(format!("detail_tab_{label}")), Sense::click());
        if resp.clicked() { state.detail_tab = tab; }

        let hovered = resp.hovered();
        let text_col = if is_active || hovered { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY };
        ui.painter().text(
            Pos2::new(tx + tab_w * 0.5, rect.center().y),
            Align2::CENTER_CENTER,
            label,
            font,
            text_col,
        );
        // Active underline (2px white)
        if is_active {
            let underline = Rect::from_min_size(
                Pos2::new(tx + 4.0, rect.bottom() - 2.0),
                Vec2::new(tab_w - 8.0, 2.0),
            );
            ui.painter().rect_filled(underline, CornerRadius::same(1), theme::TEXT_PRIMARY);
        }
        tx += tab_w + 2.0;
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// OVERVIEW TAB
// ─────────────────────────────────────────────────────────────────────────────

fn render_overview_tab(ui: &mut Ui, idx: usize, state: &PluginsPageState) {
    let plugin = &state.plugins[idx];
    let avail_w = ui.available_width();

    // ── Screenshot placeholders ───────────────────────────────────────────────
    ui.label(
        egui::RichText::new("SCREENSHOTS")
            .font(theme::font(Weight::SemiBold, 10.0))
            .color(theme::TEXT_MUTED),
    );
    ui.add_space(6.0);

    let shot_w = (avail_w - 10.0) * 0.5;
    let shot_h = shot_w * 9.0 / 16.0;

    ui.horizontal(|h| {
        h.spacing_mut().item_spacing.x = 10.0;
        for caption in ["Timeline view", "Settings panel"] {
            let (r, _) = h.allocate_exact_size(Vec2::new(shot_w, shot_h + 18.0), Sense::hover());
            let p = h.painter();
            let img_rect = Rect::from_min_size(r.min, Vec2::new(shot_w, shot_h));
            p.rect_filled(img_rect, CornerRadius::same(6), Color32::from_rgb(0x14, 0x14, 0x14));
            p.rect_stroke(img_rect, CornerRadius::same(6), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
            // subtle placeholder visual
            p.line_segment([img_rect.left_top() + Vec2::new(10.0, 10.0), img_rect.right_bottom() - Vec2::new(10.0, 10.0)], Stroke::new(1.0, theme::BORDER_SECONDARY));
            p.line_segment([img_rect.right_top() + Vec2::new(-10.0, 10.0), img_rect.left_bottom() + Vec2::new(10.0, -10.0)], Stroke::new(1.0, theme::BORDER_SECONDARY));
            p.text(img_rect.center(), Align2::CENTER_CENTER, "Screenshot placeholder", theme::font(Weight::Regular, 10.5), theme::TEXT_MUTED);
            p.text(Pos2::new(r.left(), r.bottom() - 2.0), Align2::LEFT_BOTTOM, caption, theme::font(Weight::Regular, 11.0), theme::TEXT_MUTED);
        }
    });

    ui.add_space(16.0);

    // ── Description panel ─────────────────────────────────────────────────────
    render_panel_heading(ui, "Description");
    ui.add_space(6.0);
    let (d_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 70.0), Sense::hover());
    ui.painter().rect_filled(d_rect, CornerRadius::same(7), theme::SURFACE_ELEVATED);
    ui.painter().rect_stroke(d_rect, CornerRadius::same(7), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
    let mut desc_child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(d_rect.shrink2(Vec2::new(14.0, 10.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    desc_child.add(egui::Label::new(
        egui::RichText::new(&plugin.long_description)
            .font(theme::font(Weight::Regular, 12.5))
            .color(theme::TEXT_SECONDARY),
    ).wrap());

    ui.add_space(14.0);

    // ── What it adds ──────────────────────────────────────────────────────────
    render_panel_heading(ui, "What it adds");
    ui.add_space(6.0);

    let (tools_rect, _) = ui.allocate_exact_size(
        Vec2::new(avail_w, 20.0 + (plugin.tools.len() as f32 / 2.0).ceil() * 46.0 + 50.0),
        Sense::hover(),
    );
    let p = ui.painter();
    p.rect_filled(tools_rect, CornerRadius::same(7), theme::SURFACE_ELEVATED);
    p.rect_stroke(tools_rect, CornerRadius::same(7), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);

    let tools_inner = tools_rect.shrink2(Vec2::new(12.0, 12.0));
    let card_w = (tools_inner.width() - 10.0) * 0.5;
    let card_h = 42.0;

    for (i, tool) in plugin.tools.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let card_x = tools_inner.left() + col as f32 * (card_w + 10.0);
        let card_y = tools_inner.top() + row as f32 * (card_h + 6.0);
        let card_rect = Rect::from_min_size(Pos2::new(card_x, card_y), Vec2::new(card_w, card_h));
        p.rect_filled(card_rect, CornerRadius::same(5), Color32::from_rgb(0x17, 0x17, 0x17));
        p.rect_stroke(card_rect, CornerRadius::same(5), Stroke::new(1.0, theme::BORDER_SECONDARY), StrokeKind::Inside);
        p.text(
            Pos2::new(card_rect.left() + 10.0, card_rect.top() + 7.0),
            Align2::LEFT_TOP,
            &tool.title,
            theme::font(Weight::SemiBold, 11.5),
            theme::TEXT_PRIMARY,
        );
        p.text(
            Pos2::new(card_rect.left() + 10.0, card_rect.top() + 22.0),
            Align2::LEFT_TOP,
            &tool.description,
            theme::font(Weight::Regular, 10.5),
            theme::TEXT_SECONDARY,
        );
    }

    // Try asking the agent prompts
    let prompts_y = tools_inner.top() + (plugin.tools.len() as f32 / 2.0).ceil() * (card_h + 6.0) + 4.0;
    p.line_segment(
        [Pos2::new(tools_inner.left(), prompts_y - 2.0), Pos2::new(tools_inner.right(), prompts_y - 2.0)],
        Stroke::new(1.0, theme::BORDER_SECONDARY),
    );
    p.text(
        Pos2::new(tools_inner.left(), prompts_y + 6.0),
        Align2::LEFT_TOP,
        "TRY ASKING THE AGENT",
        theme::font(Weight::SemiBold, 10.0),
        theme::TEXT_MUTED,
    );

    // Prompt chips
    let mut chip_x = tools_inner.left();
    let chip_y = prompts_y + 20.0;
    for prompt in &plugin.agent_prompts {
        let font = theme::font(Weight::Regular, 10.5);
        let tw = measure(ui, prompt, &font, theme::TEXT_SECONDARY);
        let chip_w = tw + 16.0;
        let chip_rect = Rect::from_min_size(Pos2::new(chip_x, chip_y), Vec2::new(chip_w, 20.0));
        p.rect_filled(chip_rect, CornerRadius::same(5), Color32::from_rgb(0x1A, 0x1A, 0x1A));
        p.rect_stroke(chip_rect, CornerRadius::same(5), Stroke::new(1.0, theme::BORDER_SECONDARY), StrokeKind::Inside);
        p.text(chip_rect.center(), Align2::CENTER_CENTER, prompt, font, theme::TEXT_SECONDARY);
        chip_x += chip_w + 6.0;
    }

    ui.add_space(14.0);

    // ── Three bottom info panels ──────────────────────────────────────────────
    let panel_h = 100.0;
    let panel_w = (avail_w - 14.0) / 3.0;

    let perms_str = plugin.permissions.join(", ");
    let panels: [(&str, Vec<(&str, &str)>); 3] = [
        ("Compatibility", vec![
            ("Splic version", plugin.compat_splic.as_str()),
            ("Platforms", plugin.compat_platforms.as_str()),
        ]),
        ("Permissions", vec![
            ("Required", perms_str.as_str()),
        ]),
        ("Details", vec![
            ("Publisher", plugin.publisher.as_str()),
            ("Size", plugin.size.as_str()),
            ("Updated", plugin.updated.as_str()),
        ]),
    ];

    ui.horizontal(|h| {
        h.spacing_mut().item_spacing.x = 7.0;
        for (title, rows) in &panels {
            let (p_rect, _) = h.allocate_exact_size(Vec2::new(panel_w, panel_h), Sense::hover());
            let pp = h.painter();
            pp.rect_filled(p_rect, CornerRadius::same(7), theme::SURFACE_ELEVATED);
            pp.rect_stroke(p_rect, CornerRadius::same(7), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);
            pp.text(
                Pos2::new(p_rect.left() + 12.0, p_rect.top() + 10.0),
                Align2::LEFT_TOP,
                title,
                theme::font(Weight::SemiBold, 11.0),
                theme::TEXT_PRIMARY,
            );
            let mut ry = p_rect.top() + 28.0;
            for (key, val) in rows {
                pp.text(
                    Pos2::new(p_rect.left() + 12.0, ry),
                    Align2::LEFT_TOP,
                    &format!("{key}: {val}"),
                    theme::font(Weight::Regular, 10.5),
                    theme::TEXT_SECONDARY,
                );
                ry += 16.0;
            }
        }
    });

    ui.add_space(20.0);
}

// ─────────────────────────────────────────────────────────────────────────────
// AGENT SKILLS TAB
// ─────────────────────────────────────────────────────────────────────────────

fn render_agent_skills_tab(ui: &mut Ui, idx: usize, state: &PluginsPageState) {
    let plugin = &state.plugins[idx];
    let avail_w = ui.available_width();

    render_panel_heading(ui, "Agent skills");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("These skills are available to the Splic Agent when this plugin is enabled.")
            .font(theme::font(Weight::Regular, 12.0))
            .color(theme::TEXT_SECONDARY),
    );
    ui.add_space(10.0);

    for (i, tool) in plugin.tools.iter().enumerate() {
        let (r, _) = ui.allocate_exact_size(Vec2::new(avail_w, 50.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, CornerRadius::same(7), theme::SURFACE_ELEVATED);
        p.rect_stroke(r, CornerRadius::same(7), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);

        // Index circle
        let circle_c = Pos2::new(r.left() + 20.0, r.center().y);
        p.circle_filled(circle_c, 11.0, Color32::from_rgb(0x1E, 0x1E, 0x1E));
        p.circle_stroke(circle_c, 11.0, Stroke::new(1.0, theme::BORDER_PRIMARY));
        p.text(
            circle_c,
            Align2::CENTER_CENTER,
            &(i + 1).to_string(),
            theme::font(Weight::Medium, 10.5),
            theme::TEXT_MUTED,
        );

        draw_sparkle(p, Pos2::new(r.left() + 42.0, r.center().y), 10.0, theme::TEXT_MUTED);

        let tx = r.left() + 56.0;
        p.text(
            Pos2::new(tx, r.top() + 10.0),
            Align2::LEFT_TOP,
            &tool.title,
            theme::font(Weight::SemiBold, 12.0),
            theme::TEXT_PRIMARY,
        );
        p.text(
            Pos2::new(tx, r.top() + 26.0),
            Align2::LEFT_TOP,
            &tool.description,
            theme::font(Weight::Regular, 11.0),
            theme::TEXT_SECONDARY,
        );

        ui.add_space(5.0);
    }

    ui.add_space(14.0);
    render_panel_heading(ui, "Example prompts");
    ui.add_space(6.0);

    for prompt in &plugin.agent_prompts {
        let (r, _) = ui.allocate_exact_size(Vec2::new(avail_w, 32.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, CornerRadius::same(5), Color32::from_rgb(0x14, 0x14, 0x14));
        p.rect_stroke(r, CornerRadius::same(5), Stroke::new(1.0, theme::BORDER_SECONDARY), StrokeKind::Inside);
        p.text(
            Pos2::new(r.left() + 12.0, r.center().y),
            Align2::LEFT_CENTER,
            &format!("\"{}\"", prompt),
            theme::font(Weight::Regular, 11.5),
            theme::TEXT_SECONDARY,
        );
        ui.add_space(4.0);
    }
    ui.add_space(20.0);
}

// ─────────────────────────────────────────────────────────────────────────────
// CHANGELOG TAB
// ─────────────────────────────────────────────────────────────────────────────

fn render_changelog_tab(ui: &mut Ui, idx: usize, state: &PluginsPageState) {
    let plugin = &state.plugins[idx];
    let avail_w = ui.available_width();

    render_panel_heading(ui, "Version history");
    ui.add_space(10.0);

    for entry in &plugin.changelog {
        let notes_h = entry.notes.len() as f32 * 18.0;
        let card_h = 46.0 + notes_h;

        let (r, _) = ui.allocate_exact_size(Vec2::new(avail_w, card_h), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, CornerRadius::same(7), theme::SURFACE_ELEVATED);
        p.rect_stroke(r, CornerRadius::same(7), Stroke::new(1.0, theme::BORDER_PRIMARY), StrokeKind::Inside);

        // Version + date header
        p.text(
            Pos2::new(r.left() + 14.0, r.top() + 12.0),
            Align2::LEFT_TOP,
            &format!("v{}", entry.version),
            theme::font(Weight::SemiBold, 13.0),
            theme::TEXT_PRIMARY,
        );
        p.text(
            Pos2::new(r.right() - 14.0, r.top() + 14.0),
            Align2::RIGHT_TOP,
            &entry.date,
            theme::font(Weight::Regular, 11.0),
            theme::TEXT_MUTED,
        );

        p.line_segment(
            [Pos2::new(r.left(), r.top() + 32.0), Pos2::new(r.right(), r.top() + 32.0)],
            Stroke::new(1.0, theme::BORDER_SECONDARY),
        );

        // Notes
        for (j, note) in entry.notes.iter().enumerate() {
            let ny = r.top() + 38.0 + j as f32 * 18.0;
            p.circle_filled(Pos2::new(r.left() + 20.0, ny + 7.0), 2.0, theme::TEXT_MUTED);
            p.text(
                Pos2::new(r.left() + 30.0, ny),
                Align2::LEFT_TOP,
                note,
                theme::font(Weight::Regular, 11.5),
                theme::TEXT_SECONDARY,
            );
        }

        ui.add_space(6.0);
    }
    ui.add_space(20.0);
}

// ─────────────────────────────────────────────────────────────────────────────
// PERMISSIONS TAB
// ─────────────────────────────────────────────────────────────────────────────

fn render_permissions_tab(ui: &mut Ui, idx: usize, state: &PluginsPageState) {
    let plugin = &state.plugins[idx];
    let avail_w = ui.available_width();

    render_panel_heading(ui, "Requested permissions");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("These permissions are required for the plugin to function. No permissions are granted beyond what is listed here.")
            .font(theme::font(Weight::Regular, 12.0))
            .color(theme::TEXT_SECONDARY),
    );
    ui.add_space(10.0);

    // All known permissions
    let all_perms = [
        "Read project media",
        "Write project media",
        "Use AI agent",
        "Network access",
        "File system access",
    ];

    for perm in all_perms {
        let granted = plugin.permissions.iter().any(|p| p == perm);
        let (r, _) = ui.allocate_exact_size(Vec2::new(avail_w, 36.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, CornerRadius::same(5), theme::SURFACE_ELEVATED);
        p.rect_stroke(r, CornerRadius::same(5), Stroke::new(1.0, theme::BORDER_SECONDARY), StrokeKind::Inside);

        let (dot_col, state_text) = if granted {
            (theme::STATUS_GREEN, "Allowed")
        } else {
            (Color32::from_rgb(0x40, 0x40, 0x40), "None")
        };

        p.circle_filled(Pos2::new(r.left() + 16.0, r.center().y), 4.0, dot_col);
        p.text(
            Pos2::new(r.left() + 30.0, r.center().y),
            Align2::LEFT_CENTER,
            perm,
            theme::font(Weight::Medium, 12.0),
            if granted { theme::TEXT_PRIMARY } else { theme::TEXT_MUTED },
        );
        p.text(
            Pos2::new(r.right() - 14.0, r.center().y),
            Align2::RIGHT_CENTER,
            state_text,
            theme::font(Weight::Regular, 11.0),
            if granted { theme::TEXT_SECONDARY } else { theme::TEXT_MUTED },
        );

        ui.add_space(4.0);
    }
    ui.add_space(20.0);
}

// ─────────────────────────────────────────────────────────────────────────────
// HELPERS
// ─────────────────────────────────────────────────────────────────────────────

fn render_panel_heading(ui: &mut Ui, title: &str) {
    ui.label(
        egui::RichText::new(title.to_uppercase())
            .font(theme::font(Weight::SemiBold, 10.0))
            .color(theme::TEXT_MUTED),
    );
}
