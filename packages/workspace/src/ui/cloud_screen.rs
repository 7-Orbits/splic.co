//! Splic Desktop Cloud Library Page — Professional Monochrome Design.
//!
//! Provides the complete Cloud Library view:
//! - Header strip with breadcrumb context, H1, live storage meter, and primary Upload button.
//! - Storage full banner (when space is exhausted or dev previewed).
//! - Two-column responsive layout (stacks below 1100px):
//!   - Left column (240px): Folder tree ("LIBRARY") with expandable hierarchy, counts, and
//!     "Storage by type" monochrome breakdown.
//!   - Right column:
//!     - Toolbar with breadcrumb, search ('/' focus), sort dropdown & order toggle,
//!       List/Grid segmented control, and content filter chips.
//!     - Bulk action bar (replaces header when items are selected).
//!     - File List (56px rows, 40px thumbnails, format tags, hover actions) & File Grid (16:9 cards).
//!     - Upload Queue panel docked below (collapsible, progress bars, pause/resume, retry, auto-clear).
//!     - Modals: Rename (inline), Delete confirmation, Move destination selector, Drag-and-drop overlay.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Color32, CornerRadius, Event, Key, Layout, Modifiers, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use super::cloud_mock::{
    format_bytes, CloudFile, CloudFileFormat, CloudStorageState, QueueItem, QueueStatus,
};
use super::components::{draw_search_icon, measure};
use crate::theme::{self, Weight};

// ── Color and Styling Tokens ──────────────────────────────────────────────────
const COLOR_APP_BG: Color32 = Color32::from_rgb(0x0C, 0x0C, 0x0C);
const COLOR_PANEL: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
const COLOR_ELEVATED: Color32 = Color32::from_rgb(0x18, 0x18, 0x18);
const COLOR_SELECTED_ROW: Color32 = Color32::from_rgb(0x18, 0x18, 0x18);
const COLOR_HOVER_ROW: Color32 = Color32::from_rgb(0x15, 0x15, 0x15);
const COLOR_FOLDER_SELECTED: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1B);
const COLOR_INPUT: Color32 = Color32::from_rgb(0x0E, 0x0E, 0x0E);
const COLOR_BORDER: Color32 = Color32::from_rgb(0x23, 0x23, 0x23);
const COLOR_BORDER_STRONG: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x2E);
const COLOR_TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
const COLOR_TEXT_SECONDARY: Color32 = Color32::from_rgb(0xA6, 0xA6, 0xA6);
const COLOR_TEXT_MUTED: Color32 = Color32::from_rgb(0x85, 0x85, 0x85);
const COLOR_SUCCESS_DOT: Color32 = Color32::from_rgb(0x5F, 0xD3, 0x8D);
const COLOR_WARNING_AMBER: Color32 = Color32::from_rgb(0xE0, 0xB2, 0x5A);
const COLOR_ERROR_DOT: Color32 = Color32::from_rgb(0xE5, 0x73, 0x6F);
const COLOR_TRACK: Color32 = Color32::from_rgb(0x20, 0x20, 0x20);

/// Sort field options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SortField {
    Date,
    Name,
    Size,
    Format,
}

impl SortField {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Date => "Date",
            Self::Name => "Name",
            Self::Size => "Size",
            Self::Format => "Format",
        }
    }
}

/// View mode toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ViewMode {
    List,
    Grid,
}

/// Filter chip categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FilterCategory {
    All,
    Video,
    Audio,
    Images,
    Projects,
}

impl FilterCategory {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Images => "Images",
            Self::Projects => "Projects",
        }
    }
}

/// In-memory state of the Cloud Library page.
#[derive(Debug, Clone)]
pub(crate) struct CloudLibraryState {
    pub(crate) storage: CloudStorageState,
    pub(crate) selected_folder_id: String,
    pub(crate) podcasts_expanded: bool,
    pub(crate) search_query: String,
    pub(crate) search_focused: bool,
    pub(crate) sort_field: SortField,
    pub(crate) sort_ascending: bool,
    pub(crate) sort_dropdown_open: bool,
    pub(crate) view_mode: ViewMode,
    pub(crate) active_filter: FilterCategory,
    pub(crate) selected_file_ids: HashSet<String>,
    pub(crate) last_clicked_id: Option<String>,
    // Dialog & Action states
    pub(crate) renaming_file_id: Option<String>,
    pub(crate) rename_buffer: String,
    pub(crate) delete_dialog_file_ids: Option<Vec<String>>,
    pub(crate) move_dialog_file_ids: Option<Vec<String>>,
    pub(crate) move_target_folder_id: String,
    // Upload & Queue panel
    pub(crate) queue_collapsed: bool,
    pub(crate) is_drag_over: bool,
    pub(crate) last_sim_step: Instant,
}

impl Default for CloudLibraryState {
    fn default() -> Self {
        Self {
            storage: CloudStorageState::default(),
            selected_folder_id: "podcasts_s2".into(),
            podcasts_expanded: true,
            search_query: String::new(),
            search_focused: false,
            sort_field: SortField::Date,
            sort_ascending: false,
            sort_dropdown_open: false,
            view_mode: ViewMode::List,
            active_filter: FilterCategory::All,
            selected_file_ids: HashSet::new(),
            last_clicked_id: None,
            renaming_file_id: None,
            rename_buffer: String::new(),
            delete_dialog_file_ids: None,
            move_dialog_file_ids: None,
            move_target_folder_id: "podcasts_s2".into(),
            queue_collapsed: false,
            is_drag_over: false,
            last_sim_step: Instant::now(),
        }
    }
}

impl CloudLibraryState {
    /// Update simulated uploads over time.
    pub(crate) fn tick_simulation(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_sim_step).as_secs_f32();
        self.last_sim_step = now;

        let mut newly_completed: Vec<(String, String, u64)> = Vec::new();
        let mut has_active = false;

        for item in &mut self.storage.queue {
            match &mut item.status {
                QueueStatus::Uploading { progress, is_paused } => {
                    if !*is_paused {
                        has_active = true;
                        // advance 6% per second
                        *progress += dt * 0.08;
                        if *progress >= 1.0 {
                            item.status = QueueStatus::Completed {
                                completed_at: Instant::now(),
                            };
                            newly_completed.push((
                                item.target_folder_id.clone(),
                                item.filename.clone(),
                                item.size_bytes,
                            ));
                        }
                    }
                }
                QueueStatus::Completed { completed_at } => {
                    if completed_at.elapsed() >= Duration::from_secs(5) {
                        // Will be cleared by retention cleanup
                    } else {
                        has_active = true;
                    }
                }
                QueueStatus::Failed(_) => {}
            }
        }

        // Add newly completed files to the library
        for (folder_id, filename, size_bytes) in newly_completed {
            let format = CloudFileFormat::from_filename(&filename);
            let id = format!("file_{}_{}", folder_id, self.storage.files.len() + 1);
            self.storage.files.insert(
                0,
                CloudFile {
                    id,
                    folder_id,
                    name: filename,
                    size_bytes,
                    format,
                    uploaded_date: "Just now".into(),
                    timestamp: 1731456000,
                },
            );
            self.storage.recalculate_usage();
        }

        // Auto-clear items completed for > 5 seconds
        self.storage.queue.retain(|item| match item.status {
            QueueStatus::Completed { completed_at } => completed_at.elapsed() < Duration::from_secs(5),
            _ => true,
        });

        if has_active {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    /// Resolve the folder path string for the currently selected folder.
    pub(crate) fn current_folder_path(&self) -> String {
        self.storage
            .folders
            .iter()
            .find(|f| f.id == self.selected_folder_id)
            .map(|f| f.path.clone())
            .unwrap_or_else(|| "Cloud / Library".into())
    }

    /// Add a simulated new upload to the queue.
    pub(crate) fn enqueue_mock_upload(&mut self, filename: &str, size_bytes: u64) {
        let id = format!("q_up_{}", self.storage.queue.len() + 1);
        self.storage.queue.push(QueueItem {
            id,
            target_folder_id: self.selected_folder_id.clone(),
            filename: filename.to_string(),
            size_bytes,
            status: QueueStatus::Uploading {
                progress: 0.05,
                is_paused: false,
            },
        });
        self.queue_collapsed = false;
    }
}

/// Main entry point to render the Cloud Library page.
pub(crate) fn render_cloud_library_page(
    ui: &mut Ui,
    rect: Rect,
    state: &mut CloudLibraryState,
) {
    let ctx = ui.ctx().clone();
    state.tick_simulation(&ctx);

    // Global keyboard handling for "/" to focus search, Esc to clear selection
    let input = ui.input(|i| i.clone());
    for event in &input.events {
        if let Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = event
        {
            if *key == Key::Slash && modifiers.is_none() && !state.search_focused {
                state.search_focused = true;
            } else if *key == Key::Escape {
                if state.renaming_file_id.is_some() {
                    state.renaming_file_id = None;
                } else if state.delete_dialog_file_ids.is_some() {
                    state.delete_dialog_file_ids = None;
                } else if state.move_dialog_file_ids.is_some() {
                    state.move_dialog_file_ids = None;
                } else if state.sort_dropdown_open {
                    state.sort_dropdown_open = false;
                } else {
                    state.selected_file_ids.clear();
                }
            } else if *key == Key::A && modifiers.matches_logically(Modifiers::COMMAND) {
                // Select all files visible in current folder
                let visible = get_filtered_files(state);
                for f in visible {
                    state.selected_file_ids.insert(f.id.clone());
                }
            }
        }
    }

    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, COLOR_APP_BG);

    // Shrink slightly inside the workspace region
    let content_rect = rect.shrink2(Vec2::new(24.0, 18.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(content_rect)
            .layout(Layout::top_down(Align::Min)),
    );

    // 1. Header Strip
    render_header_strip(&mut child, state);
    child.add_space(14.0);

    // 2. Storage-full Banner (only if full or dev forced)
    if state.storage.is_storage_full() {
        render_storage_full_banner(&mut child, state);
        child.add_space(14.0);
    }

    // 3. Two-Column Body (Folder tree on left, Files/Uploads on right)
    let body_rect = child.available_rect_before_wrap();
    render_two_column_body(&mut child, body_rect, state);

    // 4. Overlays & Dialogs
    if state.delete_dialog_file_ids.is_some() {
        render_delete_dialog(ui, content_rect, state);
    }
    if state.move_dialog_file_ids.is_some() {
        render_move_dialog(ui, content_rect, state);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 1. HEADER STRIP
// ─────────────────────────────────────────────────────────────────────────────

fn render_header_strip(ui: &mut Ui, state: &mut CloudLibraryState) {
    let row_rect = ui.available_rect_before_wrap();
    let row_h = 44.0;
    let header_rect = Rect::from_min_size(row_rect.min, Vec2::new(row_rect.width(), row_h));
    let painter = ui.painter().clone();

    // Section Mono Label "WORKSPACE"
    let mono_font = theme::font(Weight::SemiBold, 10.5);
    painter.text(
        Pos2::new(header_rect.left(), header_rect.top() + 4.0),
        Align2::LEFT_TOP,
        "WORKSPACE",
        mono_font.clone(),
        COLOR_TEXT_MUTED,
    );

    // H1 "Cloud Library" (24px, 600 weight)
    painter.text(
        Pos2::new(header_rect.left(), header_rect.top() + 18.0),
        Align2::LEFT_TOP,
        "Cloud Library",
        theme::font(Weight::SemiBold, 24.0),
        COLOR_TEXT_PRIMARY,
    );

    // Right side: Storage Meter & Upload Button
    let mut right_cursor = header_rect.right();

    // Dev preview banner button (small mono helper)
    let dev_label = if state.storage.dev_force_storage_full {
        "[Dev: Banner ON]"
    } else {
        "[Dev: Banner OFF]"
    };
    let dev_font = theme::font(Weight::Regular, 10.0);
    let dev_w = measure(ui, dev_label, &dev_font, COLOR_TEXT_MUTED) + 12.0;
    let dev_rect = Rect::from_min_size(
        Pos2::new(right_cursor - dev_w, header_rect.top() + 6.0),
        Vec2::new(dev_w, 28.0),
    );
    let dev_resp = ui.interact(dev_rect, ui.id().with("dev_banner_btn"), Sense::click());
    if dev_resp.clicked() {
        state.storage.dev_force_storage_full = !state.storage.dev_force_storage_full;
    }
    let dev_text_color = if state.storage.dev_force_storage_full {
        COLOR_WARNING_AMBER
    } else if dev_resp.hovered() {
        COLOR_TEXT_SECONDARY
    } else {
        COLOR_TEXT_MUTED
    };
    painter.text(
        dev_rect.center(),
        Align2::CENTER_CENTER,
        dev_label,
        dev_font,
        dev_text_color,
    );
    right_cursor -= dev_w + 14.0;

    // Primary "Upload" button (solid #F2F2F2, 7px radius, upload arrow icon)
    let upload_w = 104.0;
    let upload_h = 32.0;
    let upload_rect = Rect::from_min_size(
        Pos2::new(right_cursor - upload_w, header_rect.top() + 4.0),
        Vec2::new(upload_w, upload_h),
    );
    let upload_resp = ui.interact(upload_rect, ui.id().with("hdr_upload_btn"), Sense::click());
    let upload_hover = upload_resp.hovered();
    let upload_bg = if upload_hover {
        Color32::from_rgb(0xFA, 0xFA, 0xFA)
    } else {
        Color32::from_rgb(0xF2, 0xF2, 0xF2)
    };
    painter.rect_filled(upload_rect, CornerRadius::same(7), upload_bg);

    // Upload Arrow Icon + Text
    let arrow_cx = upload_rect.left() + 20.0;
    let arrow_cy = upload_rect.center().y;
    painter.line_segment(
        [Pos2::new(arrow_cx, arrow_cy + 5.0), Pos2::new(arrow_cx, arrow_cy - 5.0)],
        Stroke::new(1.8, Color32::from_rgb(0x0C, 0x0C, 0x0C)),
    );
    painter.line_segment(
        [Pos2::new(arrow_cx - 4.0, arrow_cy - 1.0), Pos2::new(arrow_cx, arrow_cy - 5.0)],
        Stroke::new(1.8, Color32::from_rgb(0x0C, 0x0C, 0x0C)),
    );
    painter.line_segment(
        [Pos2::new(arrow_cx + 4.0, arrow_cy - 1.0), Pos2::new(arrow_cx, arrow_cy - 5.0)],
        Stroke::new(1.8, Color32::from_rgb(0x0C, 0x0C, 0x0C)),
    );

    painter.text(
        Pos2::new(upload_rect.left() + 32.0, upload_rect.center().y),
        Align2::LEFT_CENTER,
        "Upload",
        theme::font(Weight::SemiBold, 12.5),
        Color32::from_rgb(0x0C, 0x0C, 0x0C),
    );

    if upload_resp.clicked() {
        // Enqueue mock files to simulate native picker
        let count = state.storage.files.len() + 1;
        state.enqueue_mock_upload(&format!("clip_take_{count:02}.mp4"), 780_000_000);
    }
    right_cursor -= upload_w + 24.0;

    // Storage Meter: "18.4 GB of 50 GB used" with 4px progress bar ~180px wide
    let meter_w = 180.0;
    let usage_frac = state.storage.usage_fraction();
    let is_full = state.storage.is_storage_full();
    let meter_text = state.storage.storage_text();

    let meter_text_color = if is_full || usage_frac >= 0.90 {
        COLOR_WARNING_AMBER
    } else {
        COLOR_TEXT_SECONDARY
    };

    let meter_rect = Rect::from_min_size(
        Pos2::new(right_cursor - meter_w, header_rect.top() + 4.0),
        Vec2::new(meter_w, 32.0),
    );

    // Text right-aligned above the 4px bar
    painter.text(
        Pos2::new(meter_rect.right(), meter_rect.top() + 4.0),
        Align2::RIGHT_TOP,
        &meter_text,
        theme::font(Weight::Regular, 11.0),
        meter_text_color,
    );

    // 4px progress bar track and white fill
    let bar_rect = Rect::from_min_size(
        Pos2::new(meter_rect.left(), meter_rect.top() + 22.0),
        Vec2::new(meter_w, 4.0),
    );
    painter.rect_filled(bar_rect, CornerRadius::same(2), COLOR_TRACK);

    let fill_w = (meter_w * usage_frac).clamp(0.0, meter_w);
    let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 4.0));
    let fill_color = if is_full || usage_frac >= 0.90 {
        COLOR_WARNING_AMBER
    } else {
        Color32::WHITE
    };
    painter.rect_filled(fill_rect, CornerRadius::same(2), fill_color);

    ui.allocate_rect(header_rect, Sense::hover());
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. STORAGE-FULL BANNER
// ─────────────────────────────────────────────────────────────────────────────

fn render_storage_full_banner(ui: &mut Ui, state: &mut CloudLibraryState) {
    let avail = ui.available_rect_before_wrap();
    let banner_rect = Rect::from_min_size(avail.min, Vec2::new(avail.width(), 44.0));
    let painter = ui.painter().clone();

    // Neutral #111111 background with 1px #2E2E2E border (not colored)
    painter.rect_filled(banner_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        banner_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER_STRONG),
        StrokeKind::Inside,
    );

    // Amber dot
    let dot_center = Pos2::new(banner_rect.left() + 18.0, banner_rect.center().y);
    painter.circle_filled(dot_center, 4.0, COLOR_WARNING_AMBER);

    // Warning text
    painter.text(
        Pos2::new(banner_rect.left() + 32.0, banner_rect.center().y),
        Align2::LEFT_CENTER,
        "Storage full — free up space or upgrade",
        theme::font(Weight::Medium, 12.5),
        COLOR_TEXT_PRIMARY,
    );

    // "Manage Storage" secondary button
    let btn_w = 110.0;
    let btn_h = 28.0;
    let btn_rect = Rect::from_min_size(
        Pos2::new(banner_rect.right() - btn_w - 12.0, banner_rect.center().y - btn_h * 0.5),
        Vec2::new(btn_w, btn_h),
    );
    let btn_resp = ui.interact(btn_rect, ui.id().with("manage_storage_btn"), Sense::click());
    let btn_bg = if btn_resp.hovered() {
        COLOR_ELEVATED
    } else {
        COLOR_PANEL
    };
    painter.rect_filled(btn_rect, CornerRadius::same(6), btn_bg);
    painter.rect_stroke(
        btn_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, COLOR_BORDER_STRONG),
        StrokeKind::Inside,
    );
    painter.text(
        btn_rect.center(),
        Align2::CENTER_CENTER,
        "Manage Storage",
        theme::font(Weight::Medium, 11.5),
        COLOR_TEXT_PRIMARY,
    );

    if btn_resp.clicked() {
        // Toggle dev preview off if active
        state.storage.dev_force_storage_full = false;
    }

    ui.allocate_rect(banner_rect, Sense::hover());
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. TWO-COLUMN BODY
// ─────────────────────────────────────────────────────────────────────────────

fn render_two_column_body(ui: &mut Ui, rect: Rect, state: &mut CloudLibraryState) {
    let is_compact = rect.width() < 1100.0;

    if is_compact {
        // Stack folder tree above files
        let tree_h = 260.0;
        let tree_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), tree_h));
        render_folder_tree(ui, tree_rect, state);

        let files_rect = Rect::from_min_max(
            Pos2::new(rect.left(), rect.top() + tree_h + 16.0),
            rect.max,
        );
        render_files_and_uploads(ui, files_rect, state);
    } else {
        // Left Column (240px) & Right Column (remaining flex with 20px gap)
        let tree_w = 240.0;
        let tree_rect = Rect::from_min_size(rect.min, Vec2::new(tree_w, rect.height()));
        render_folder_tree(ui, tree_rect, state);

        let files_rect = Rect::from_min_max(
            Pos2::new(rect.left() + tree_w + 20.0, rect.top()),
            rect.max,
        );
        render_files_and_uploads(ui, files_rect, state);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. LEFT COLUMN: FOLDER TREE
// ─────────────────────────────────────────────────────────────────────────────

fn render_folder_tree(ui: &mut Ui, rect: Rect, state: &mut CloudLibraryState) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );

    let pad_x = 12.0;
    let pad_y = 12.0;
    let content_w = rect.width() - pad_x * 2.0;
    let mut cursor_y = rect.top() + pad_y;

    // Mono Label "LIBRARY"
    painter.text(
        Pos2::new(rect.left() + pad_x + 4.0, cursor_y),
        Align2::LEFT_TOP,
        "LIBRARY",
        theme::font(Weight::SemiBold, 10.5),
        COLOR_TEXT_MUTED,
    );
    cursor_y += 20.0;

    // Folder Items
    let folders = state.storage.folders.clone();
    for folder in &folders {
        // Handle hierarchy for Season 1 & Season 2 under Podcasts
        if folder.parent_id.is_some() && !state.podcasts_expanded {
            continue;
        }

        let is_subfolder = folder.parent_id.is_some();
        let indent = if is_subfolder { 20.0 } else { 0.0 };
        let is_selected = state.selected_folder_id == folder.id;

        let row_h = 30.0;
        let row_rect = Rect::from_min_size(
            Pos2::new(rect.left() + pad_x + indent, cursor_y),
            Vec2::new(content_w - indent, row_h),
        );
        let resp = ui.interact(row_rect, ui.id().with(&folder.id), Sense::click());
        if resp.clicked() {
            state.selected_folder_id = folder.id.clone();
            state.selected_file_ids.clear();
        }

        let hovered = resp.hovered();
        let bg_fill = if is_selected {
            COLOR_FOLDER_SELECTED
        } else if hovered {
            COLOR_HOVER_ROW
        } else {
            Color32::TRANSPARENT
        };

        if bg_fill != Color32::TRANSPARENT {
            painter.rect_filled(row_rect, CornerRadius::same(6), bg_fill);
            if is_selected {
                painter.rect_stroke(
                    row_rect,
                    CornerRadius::same(6),
                    Stroke::new(1.0, COLOR_BORDER_STRONG),
                    StrokeKind::Inside,
                );
            }
        }

        // Podcasts expandable chevron
        let mut text_offset = 26.0;
        if folder.id == "podcasts" {
            let chev_rect = Rect::from_min_size(
                Pos2::new(row_rect.left() + 2.0, row_rect.center().y - 8.0),
                Vec2::new(16.0, 16.0),
            );
            let chev_resp = ui.interact(chev_rect, ui.id().with("podcasts_chev"), Sense::click());
            if chev_resp.clicked() {
                state.podcasts_expanded = !state.podcasts_expanded;
            }
            let chev_str = if state.podcasts_expanded { "▼" } else { "▶" };
            painter.text(
                chev_rect.center(),
                Align2::CENTER_CENTER,
                chev_str,
                theme::font(Weight::Regular, 8.0),
                COLOR_TEXT_MUTED,
            );
            text_offset += 6.0;
        }

        // Folder Icon
        let icon_center = Pos2::new(row_rect.left() + (text_offset - 14.0), row_rect.center().y);
        let icon_color = if is_selected {
            COLOR_TEXT_PRIMARY
        } else if hovered {
            COLOR_TEXT_SECONDARY
        } else {
            COLOR_TEXT_MUTED
        };
        draw_folder_icon(&painter, icon_center, icon_color);

        // Folder Name
        painter.text(
            Pos2::new(row_rect.left() + text_offset, row_rect.center().y),
            Align2::LEFT_CENTER,
            &folder.name,
            theme::font(Weight::Medium, 12.0),
            if is_selected { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_SECONDARY },
        );

        // File Count Badge
        let count = state.storage.count_for_folder(&folder.id);
        let count_str = count.to_string();
        painter.text(
            Pos2::new(row_rect.right() - 8.0, row_rect.center().y),
            Align2::RIGHT_CENTER,
            &count_str,
            theme::font(Weight::Regular, 10.5),
            COLOR_TEXT_MUTED,
        );

        cursor_y += row_h + 2.0;
    }

    // ── Bottom: "Storage by type" Breakdown ──────────────────────────────────
    let bottom_h = 105.0;
    let breakdown_y = rect.bottom() - bottom_h - pad_y;

    // Divider line
    painter.line_segment(
        [Pos2::new(rect.left() + pad_x, breakdown_y), Pos2::new(rect.right() - pad_x, breakdown_y)],
        Stroke::new(1.0, COLOR_BORDER),
    );

    let mut b_cursor_y = breakdown_y + 10.0;
    painter.text(
        Pos2::new(rect.left() + pad_x + 4.0, b_cursor_y),
        Align2::LEFT_TOP,
        "STORAGE BY TYPE",
        theme::font(Weight::SemiBold, 10.0),
        COLOR_TEXT_MUTED,
    );
    b_cursor_y += 18.0;

    let total_used = state.storage.used_bytes.max(1) as f32;
    let types = [
        ("Video", state.storage.breakdown.video_bytes, 0.90),
        ("Audio", state.storage.breakdown.audio_bytes, 0.50),
        ("Other", state.storage.breakdown.other_bytes, 0.25),
    ];

    for (type_name, bytes, opacity) in types {
        let frac = (bytes as f32 / total_used).clamp(0.05, 1.0);
        let size_label = format_bytes(bytes);

        // Type label on left, mono size on right
        painter.text(
            Pos2::new(rect.left() + pad_x + 4.0, b_cursor_y),
            Align2::LEFT_TOP,
            type_name,
            theme::font(Weight::Regular, 11.0),
            COLOR_TEXT_SECONDARY,
        );
        painter.text(
            Pos2::new(rect.right() - pad_x - 4.0, b_cursor_y),
            Align2::RIGHT_TOP,
            &size_label,
            theme::font(Weight::Regular, 10.5),
            COLOR_TEXT_MUTED,
        );
        b_cursor_y += 14.0;

        // Thin white bar at specified opacity level (no colors)
        let bar_w = content_w - 8.0;
        let bar_rect = Rect::from_min_size(
            Pos2::new(rect.left() + pad_x + 4.0, b_cursor_y),
            Vec2::new(bar_w, 3.0),
        );
        painter.rect_filled(bar_rect, CornerRadius::same(1), COLOR_TRACK);

        let active_w = bar_w * frac;
        let active_bar = Rect::from_min_size(bar_rect.min, Vec2::new(active_w, 3.0));
        let alpha = (opacity * 255.0) as u8;
        painter.rect_filled(
            active_bar,
            CornerRadius::same(1),
            Color32::from_rgba_unmultiplied(255, 255, 255, alpha),
        );

        b_cursor_y += 8.0;
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. RIGHT COLUMN: FILES AND UPLOADS
// ─────────────────────────────────────────────────────────────────────────────

fn render_files_and_uploads(ui: &mut Ui, rect: Rect, state: &mut CloudLibraryState) {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );

    // Toolbar Row
    render_toolbar_row(&mut child, state);
    child.add_space(10.0);

    // Upload Queue Panel (docked below, collapsible)
    let queue_items = state.storage.queue.clone();
    let queue_height = if state.queue_collapsed {
        32.0
    } else {
        (38.0 + (queue_items.len().max(1) as f32) * 44.0).min(180.0)
    };

    let avail = child.available_rect_before_wrap();
    let file_area_h = (avail.height() - queue_height - 12.0).max(140.0);
    let file_area_rect = Rect::from_min_size(avail.min, Vec2::new(avail.width(), file_area_h));

    // Bulk Action Bar (when rows selected) OR Regular Column Header
    if !state.selected_file_ids.is_empty() {
        render_bulk_action_bar(&mut child, state);
    }

    // File List or File Grid
    let filtered_files = get_filtered_files(state);
    if state.view_mode == ViewMode::List {
        render_file_list(&mut child, file_area_rect, state, &filtered_files);
    } else {
        render_file_grid(&mut child, file_area_rect, state, &filtered_files);
    }

    child.add_space(8.0);

    // Render Docked Upload Queue Panel
    render_upload_queue_panel(&mut child, state);

    // Full area drag & drop dropzone overlay
    if state.is_drag_over {
        render_drag_drop_overlay(ui, rect, state);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 6. TOOLBAR ROW
// ─────────────────────────────────────────────────────────────────────────────

fn render_toolbar_row(ui: &mut Ui, state: &mut CloudLibraryState) {
    let avail = ui.available_rect_before_wrap();
    let toolbar_h = 36.0;
    let toolbar_rect = Rect::from_min_size(avail.min, Vec2::new(avail.width(), toolbar_h));
    let painter = ui.painter().clone();

    let mut cursor_x = toolbar_rect.left();

    // 1. Breadcrumbs "Cloud / Podcasts / Season 2"
    let current_path = state.current_folder_path();
    let segments: Vec<&str> = current_path.split(" / ").collect();
    for (idx, seg) in segments.iter().enumerate() {
        let is_last = idx == segments.len() - 1;
        let seg_font = theme::font(Weight::Medium, 12.0);
        let seg_color = if is_last {
            COLOR_TEXT_PRIMARY
        } else {
            COLOR_TEXT_MUTED
        };
        let seg_w = measure(ui, seg, &seg_font, seg_color);
        let seg_rect = Rect::from_min_size(
            Pos2::new(cursor_x, toolbar_rect.center().y - 10.0),
            Vec2::new(seg_w + 4.0, 20.0),
        );
        let resp = ui.interact(seg_rect, ui.id().with(format!("crumb_{idx}")), Sense::click());
        if resp.clicked() && !is_last {
            if *seg == "Cloud" || *seg == "All files" {
                state.selected_folder_id = "all".into();
            } else if *seg == "Podcasts" {
                state.selected_folder_id = "podcasts".into();
            }
            state.selected_file_ids.clear();
        }
        painter.text(
            seg_rect.center(),
            Align2::CENTER_CENTER,
            seg,
            seg_font,
            if resp.hovered() && !is_last { COLOR_TEXT_SECONDARY } else { seg_color },
        );
        cursor_x += seg_w + 6.0;

        if !is_last {
            painter.text(
                Pos2::new(cursor_x, toolbar_rect.center().y),
                Align2::CENTER_CENTER,
                "/",
                theme::font(Weight::Regular, 11.0),
                COLOR_TEXT_MUTED,
            );
            cursor_x += 10.0;
        }
    }

    cursor_x += 12.0;

    // 2. Type Filter Chips: All, Video, Audio, Images, Projects
    let chips = [
        FilterCategory::All,
        FilterCategory::Video,
        FilterCategory::Audio,
        FilterCategory::Images,
        FilterCategory::Projects,
    ];

    for chip in chips {
        let active = state.active_filter == chip;
        let label = chip.label();
        let font = theme::font(Weight::Medium, 11.5);
        let label_w = measure(ui, label, &font, COLOR_TEXT_PRIMARY) + 16.0;
        let chip_rect = Rect::from_min_size(
            Pos2::new(cursor_x, toolbar_rect.center().y - 12.0),
            Vec2::new(label_w, 24.0),
        );
        let resp = ui.interact(chip_rect, ui.id().with(format!("chip_{label}")), Sense::click());
        if resp.clicked() {
            state.active_filter = chip;
        }

        let bg_fill = if active {
            COLOR_ELEVATED
        } else if resp.hovered() {
            COLOR_HOVER_ROW
        } else {
            COLOR_INPUT
        };
        painter.rect_filled(chip_rect, CornerRadius::same(12), bg_fill);
        painter.rect_stroke(
            chip_rect,
            CornerRadius::same(12),
            Stroke::new(1.0, if active { COLOR_BORDER_STRONG } else { COLOR_BORDER }),
            StrokeKind::Inside,
        );

        let text_color = if active {
            COLOR_TEXT_PRIMARY
        } else if resp.hovered() {
            COLOR_TEXT_SECONDARY
        } else {
            COLOR_TEXT_MUTED
        };
        painter.text(chip_rect.center(), Align2::CENTER_CENTER, label, font, text_color);
        cursor_x += label_w + 6.0;
    }

    // Right side toolbar items: Search, Sort dropdown, List/Grid toggle
    let mut right_cursor = toolbar_rect.right();

    // List / Grid Segmented Control
    let seg_w = 64.0;
    let seg_h = 28.0;
    let seg_rect = Rect::from_min_size(
        Pos2::new(right_cursor - seg_w, toolbar_rect.center().y - seg_h * 0.5),
        Vec2::new(seg_w, seg_h),
    );
    painter.rect_filled(seg_rect, CornerRadius::same(6), COLOR_INPUT);
    painter.rect_stroke(
        seg_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );

    let list_sub = Rect::from_min_size(seg_rect.min, Vec2::new(32.0, seg_h));
    let grid_sub = Rect::from_min_size(
        Pos2::new(seg_rect.min.x + 32.0, seg_rect.min.y),
        Vec2::new(32.0, seg_h),
    );

    let list_resp = ui.interact(list_sub, ui.id().with("view_list_btn"), Sense::click());
    if list_resp.clicked() {
        state.view_mode = ViewMode::List;
    }
    let grid_resp = ui.interact(grid_sub, ui.id().with("view_grid_btn"), Sense::click());
    if grid_resp.clicked() {
        state.view_mode = ViewMode::Grid;
    }

    if state.view_mode == ViewMode::List {
        painter.rect_filled(list_sub, CornerRadius::same(5), COLOR_ELEVATED);
    } else {
        painter.rect_filled(grid_sub, CornerRadius::same(5), COLOR_ELEVATED);
    }

    // List icon (horizontal bars)
    draw_list_icon(
        &painter,
        list_sub.center(),
        if state.view_mode == ViewMode::List { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED },
    );
    // Grid icon (4 squares)
    draw_grid_icon(
        &painter,
        grid_sub.center(),
        if state.view_mode == ViewMode::Grid { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED },
    );

    right_cursor -= seg_w + 12.0;

    // Sort Dropdown & Asc/Desc Toggle
    let sort_w = 90.0;
    let sort_rect = Rect::from_min_size(
        Pos2::new(right_cursor - sort_w, toolbar_rect.center().y - 14.0),
        Vec2::new(sort_w, 28.0),
    );
    let sort_resp = ui.interact(sort_rect, ui.id().with("sort_dd_btn"), Sense::click());
    if sort_resp.clicked() {
        state.sort_dropdown_open = !state.sort_dropdown_open;
    }
    painter.rect_filled(sort_rect, CornerRadius::same(6), COLOR_INPUT);
    painter.rect_stroke(
        sort_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );
    painter.text(
        Pos2::new(sort_rect.left() + 8.0, sort_rect.center().y),
        Align2::LEFT_CENTER,
        state.sort_field.label(),
        theme::font(Weight::Medium, 11.5),
        COLOR_TEXT_PRIMARY,
    );
    painter.text(
        Pos2::new(sort_rect.right() - 8.0, sort_rect.center().y),
        Align2::RIGHT_CENTER,
        "▾",
        theme::font(Weight::Regular, 9.0),
        COLOR_TEXT_MUTED,
    );

    // Asc/Desc arrow toggle
    let order_rect = Rect::from_min_size(
        Pos2::new(right_cursor - sort_w - 30.0, toolbar_rect.center().y - 14.0),
        Vec2::new(26.0, 28.0),
    );
    let order_resp = ui.interact(order_rect, ui.id().with("order_toggle_btn"), Sense::click());
    if order_resp.clicked() {
        state.sort_ascending = !state.sort_ascending;
    }
    painter.rect_filled(order_rect, CornerRadius::same(6), COLOR_INPUT);
    painter.rect_stroke(
        order_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );
    let order_glyph = if state.sort_ascending { "▲" } else { "▼" };
    painter.text(
        order_rect.center(),
        Align2::CENTER_CENTER,
        order_glyph,
        theme::font(Weight::Regular, 9.0),
        if order_resp.hovered() { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED },
    );

    right_cursor -= sort_w + 38.0;

    // Search Input: "Search files" with "/" key hint
    let search_w = 170.0;
    let search_rect = Rect::from_min_size(
        Pos2::new(right_cursor - search_w, toolbar_rect.center().y - 14.0),
        Vec2::new(search_w, 28.0),
    );
    painter.rect_filled(search_rect, CornerRadius::same(6), COLOR_INPUT);
    painter.rect_stroke(
        search_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, if state.search_focused { COLOR_BORDER_STRONG } else { COLOR_BORDER }),
        StrokeKind::Inside,
    );

    draw_search_icon(&painter, Pos2::new(search_rect.left() + 14.0, search_rect.center().y), 11.0, COLOR_TEXT_MUTED);

    // Text box or hint
    if state.search_query.is_empty() {
        painter.text(
            Pos2::new(search_rect.left() + 26.0, search_rect.center().y),
            Align2::LEFT_CENTER,
            "Search files",
            theme::font(Weight::Regular, 11.5),
            COLOR_TEXT_MUTED,
        );
    }

    let input_rect = Rect::from_min_size(
        Pos2::new(search_rect.left() + 26.0, search_rect.top() + 4.0),
        Vec2::new(search_w - 56.0, 20.0),
    );
    let mut search_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(input_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let edit_resp = search_ui.add(
        egui::TextEdit::singleline(&mut state.search_query)
            .font(theme::font(Weight::Regular, 11.5))
            .text_color(COLOR_TEXT_PRIMARY)
            .frame(egui::Frame::NONE),
    );
    if state.search_focused {
        edit_resp.request_focus();
        state.search_focused = false;
    }

    // "/" key badge
    let key_badge = Rect::from_min_size(
        Pos2::new(search_rect.right() - 20.0, search_rect.center().y - 8.0),
        Vec2::new(14.0, 16.0),
    );
    painter.rect_filled(key_badge, CornerRadius::same(3), COLOR_ELEVATED);
    painter.text(
        key_badge.center(),
        Align2::CENTER_CENTER,
        "/",
        theme::font(Weight::Medium, 9.5),
        COLOR_TEXT_MUTED,
    );

    // If sort dropdown is open, render popover menu
    if state.sort_dropdown_open {
        render_sort_menu(ui, sort_rect, state);
    }

    ui.allocate_rect(toolbar_rect, Sense::hover());
}

fn render_sort_menu(ui: &mut Ui, target_rect: Rect, state: &mut CloudLibraryState) {
    let menu_w = 110.0;
    let menu_rect = Rect::from_min_size(
        Pos2::new(target_rect.left(), target_rect.bottom() + 4.0),
        Vec2::new(menu_w, 4.0 * 28.0 + 8.0),
    );
    let painter = ui.painter().clone();
    painter.rect_filled(menu_rect, CornerRadius::same(6), COLOR_PANEL);
    painter.rect_stroke(
        menu_rect,
        CornerRadius::same(6),
        Stroke::new(1.0, COLOR_BORDER_STRONG),
        StrokeKind::Inside,
    );

    let fields = [SortField::Date, SortField::Name, SortField::Size, SortField::Format];
    let mut item_y = menu_rect.top() + 4.0;
    for field in fields {
        let item_rect = Rect::from_min_size(
            Pos2::new(menu_rect.left() + 4.0, item_y),
            Vec2::new(menu_w - 8.0, 26.0),
        );
        let resp = ui.interact(item_rect, ui.id().with(format!("sort_item_{:?}", field)), Sense::click());
        if resp.clicked() {
            state.sort_field = field;
            state.sort_dropdown_open = false;
        }
        if resp.hovered() || state.sort_field == field {
            painter.rect_filled(item_rect, CornerRadius::same(4), COLOR_ELEVATED);
        }
        painter.text(
            Pos2::new(item_rect.left() + 8.0, item_rect.center().y),
            Align2::LEFT_CENTER,
            field.label(),
            theme::font(Weight::Medium, 11.5),
            if state.sort_field == field { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_SECONDARY },
        );
        item_y += 28.0;
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 7. BULK ACTION BAR
// ─────────────────────────────────────────────────────────────────────────────

fn render_bulk_action_bar(ui: &mut Ui, state: &mut CloudLibraryState) {
    let avail = ui.available_rect_before_wrap();
    let bar_rect = Rect::from_min_size(avail.min, Vec2::new(avail.width(), 36.0));
    let painter = ui.painter().clone();

    // Elevated selected background with strong border
    painter.rect_filled(bar_rect, CornerRadius::same(8), COLOR_ELEVATED);
    painter.rect_stroke(
        bar_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, COLOR_BORDER_STRONG),
        StrokeKind::Inside,
    );

    let count = state.selected_file_ids.len();
    let count_text = format!("{count} selected");
    painter.text(
        Pos2::new(bar_rect.left() + 16.0, bar_rect.center().y),
        Align2::LEFT_CENTER,
        &count_text,
        theme::font(Weight::SemiBold, 12.0),
        COLOR_TEXT_PRIMARY,
    );

    // Buttons: Download, Move, Delete, Clear
    let mut right_cursor = bar_rect.right() - 10.0;
    let actions = ["Clear", "Delete", "Move", "Download"];
    for action in actions {
        let btn_font = theme::font(Weight::Medium, 11.5);
        let btn_w = measure(ui, action, &btn_font, COLOR_TEXT_PRIMARY) + 18.0;
        let btn_rect = Rect::from_min_size(
            Pos2::new(right_cursor - btn_w, bar_rect.center().y - 12.0),
            Vec2::new(btn_w, 24.0),
        );
        let resp = ui.interact(btn_rect, ui.id().with(format!("bulk_{action}")), Sense::click());
        if resp.clicked() {
            match action {
                "Clear" => state.selected_file_ids.clear(),
                "Delete" => {
                    let ids: Vec<String> = state.selected_file_ids.iter().cloned().collect();
                    state.delete_dialog_file_ids = Some(ids);
                }
                "Move" => {
                    let ids: Vec<String> = state.selected_file_ids.iter().cloned().collect();
                    state.move_dialog_file_ids = Some(ids);
                }
                "Download" => {
                    for id in &state.selected_file_ids {
                        println!("Bulk download initiated for file ID: {id}");
                    }
                }
                _ => {}
            }
        }
        let bg_fill = if resp.hovered() {
            COLOR_HOVER_ROW
        } else {
            COLOR_PANEL
        };
        painter.rect_filled(btn_rect, CornerRadius::same(5), bg_fill);
        painter.rect_stroke(
            btn_rect,
            CornerRadius::same(5),
            Stroke::new(1.0, COLOR_BORDER),
            StrokeKind::Inside,
        );
        painter.text(
            btn_rect.center(),
            Align2::CENTER_CENTER,
            action,
            btn_font,
            COLOR_TEXT_PRIMARY,
        );
        right_cursor -= btn_w + 6.0;
    }

    ui.allocate_rect(bar_rect, Sense::hover());
    ui.add_space(6.0);
}

// ─────────────────────────────────────────────────────────────────────────────
// 8. FILE LIST (LIST VIEW)
// ─────────────────────────────────────────────────────────────────────────────

fn render_file_list(
    ui: &mut Ui,
    rect: Rect,
    state: &mut CloudLibraryState,
    files: &[CloudFile],
) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );

    // Scrollable file rows inside panel
    egui::ScrollArea::vertical()
        .id_salt("cloud_file_list_scroll")
        .max_height(rect.height())
        .show(ui, |s_ui| {
            let row_h = 56.0;
            let mut cursor_y = rect.top() + 6.0;
            let row_w = rect.width() - 12.0;

            for file in files {
                let row_rect = Rect::from_min_size(
                    Pos2::new(rect.left() + 6.0, cursor_y),
                    Vec2::new(row_w, row_h),
                );

                let is_selected = state.selected_file_ids.contains(&file.id);
                let row_resp = s_ui.interact(
                    row_rect,
                    s_ui.id().with(format!("row_{}", file.id)),
                    Sense::click(),
                );

                if row_resp.clicked() {
                    let input = s_ui.input(|i| i.clone());
                    if input.modifiers.shift && state.last_clicked_id.is_some() {
                        // Shift-click range select
                        if let Some(last_id) = &state.last_clicked_id {
                            let idx_a = files.iter().position(|f| &f.id == last_id).unwrap_or(0);
                            let idx_b = files.iter().position(|f| &f.id == &file.id).unwrap_or(0);
                            let start = idx_a.min(idx_b);
                            let end = idx_a.max(idx_b);
                            for f in &files[start..=end] {
                                state.selected_file_ids.insert(f.id.clone());
                            }
                        }
                    } else if input.modifiers.matches_logically(Modifiers::COMMAND) {
                        if is_selected {
                            state.selected_file_ids.remove(&file.id);
                        } else {
                            state.selected_file_ids.insert(file.id.clone());
                        }
                    } else {
                        state.selected_file_ids.clear();
                        state.selected_file_ids.insert(file.id.clone());
                    }
                    state.last_clicked_id = Some(file.id.clone());
                }

                let hovered = row_resp.hovered();
                let bg_fill = if is_selected {
                    COLOR_SELECTED_ROW
                } else if hovered {
                    COLOR_HOVER_ROW
                } else {
                    Color32::TRANSPARENT
                };

                if bg_fill != Color32::TRANSPARENT {
                    painter.rect_filled(row_rect, CornerRadius::same(8), bg_fill);
                    if is_selected {
                        painter.rect_stroke(
                            row_rect,
                            CornerRadius::same(8),
                            Stroke::new(1.0, COLOR_BORDER_STRONG),
                            StrokeKind::Inside,
                        );
                    }
                }

                // Checkbox
                let chk_rect = Rect::from_min_size(
                    Pos2::new(row_rect.left() + 12.0, row_rect.center().y - 8.0),
                    Vec2::new(16.0, 16.0),
                );
                let chk_resp = s_ui.interact(chk_rect, s_ui.id().with(format!("chk_{}", file.id)), Sense::click());
                if chk_resp.clicked() {
                    if is_selected {
                        state.selected_file_ids.remove(&file.id);
                    } else {
                        state.selected_file_ids.insert(file.id.clone());
                    }
                }
                painter.rect_filled(chk_rect, CornerRadius::same(4), COLOR_INPUT);
                painter.rect_stroke(
                    chk_rect,
                    CornerRadius::same(4),
                    Stroke::new(1.0, if is_selected { COLOR_TEXT_PRIMARY } else { COLOR_BORDER }),
                    StrokeKind::Inside,
                );
                if is_selected {
                    painter.text(
                        chk_rect.center(),
                        Align2::CENTER_CENTER,
                        "✓",
                        theme::font(Weight::SemiBold, 10.0),
                        COLOR_TEXT_PRIMARY,
                    );
                }

                // 40px Thumbnail (dashed border placeholder with icon)
                let thumb_rect = Rect::from_min_size(
                    Pos2::new(row_rect.left() + 38.0, row_rect.center().y - 20.0),
                    Vec2::new(40.0, 40.0),
                );
                painter.rect_filled(thumb_rect, CornerRadius::same(6), COLOR_INPUT);
                painter.rect_stroke(
                    thumb_rect,
                    CornerRadius::same(6),
                    Stroke::new(1.0, COLOR_BORDER_STRONG),
                    StrokeKind::Inside,
                );
                draw_format_thumbnail(&painter, thumb_rect, file.format);

                // File Name (with inline rename support)
                if state.renaming_file_id.as_deref() == Some(&file.id) {
                    let rename_rect = Rect::from_min_size(
                        Pos2::new(row_rect.left() + 90.0, row_rect.center().y - 12.0),
                        Vec2::new(220.0, 24.0),
                    );
                    painter.rect_filled(rename_rect, CornerRadius::same(4), COLOR_INPUT);
                    painter.rect_stroke(
                        rename_rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, COLOR_TEXT_PRIMARY),
                        StrokeKind::Inside,
                    );
                    let mut r_ui = s_ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(rename_rect)
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    let r_resp = r_ui.add(
                        egui::TextEdit::singleline(&mut state.rename_buffer)
                            .font(theme::font(Weight::Medium, 12.5))
                            .text_color(COLOR_TEXT_PRIMARY)
                            .frame(egui::Frame::NONE),
                    );
                    r_resp.request_focus();

                    let input = r_ui.input(|i| i.clone());
                    if input.key_pressed(Key::Enter) {
                        let new_name = state.rename_buffer.trim().to_string();
                        if !new_name.is_empty() {
                            if let Some(target) = state.storage.files.iter_mut().find(|f| f.id == file.id) {
                                target.name = new_name;
                            }
                        }
                        state.renaming_file_id = None;
                    }
                } else {
                    painter.text(
                        Pos2::new(row_rect.left() + 90.0, row_rect.center().y - 7.0),
                        Align2::LEFT_CENTER,
                        &file.name,
                        theme::font(Weight::Medium, 13.0),
                        COLOR_TEXT_PRIMARY,
                    );
                }

                // Format mono outlined tag (e.g. [MP4])
                let fmt_str = file.format.as_str();
                let fmt_font = theme::font(Weight::Medium, 9.5);
                let tag_w = measure(s_ui, fmt_str, &fmt_font, COLOR_TEXT_MUTED) + 10.0;
                let tag_rect = Rect::from_min_size(
                    Pos2::new(row_rect.left() + 90.0, row_rect.center().y + 11.0),
                    Vec2::new(tag_w, 15.0),
                );
                painter.rect_filled(tag_rect, CornerRadius::same(3), COLOR_INPUT);
                painter.rect_stroke(
                    tag_rect,
                    CornerRadius::same(3),
                    Stroke::new(1.0, COLOR_BORDER),
                    StrokeKind::Inside,
                );
                painter.text(
                    tag_rect.center(),
                    Align2::CENTER_CENTER,
                    fmt_str,
                    fmt_font,
                    COLOR_TEXT_MUTED,
                );

                // Size
                let size_text = file.formatted_size();
                painter.text(
                    Pos2::new(row_rect.right() - 280.0, row_rect.center().y),
                    Align2::LEFT_CENTER,
                    &size_text,
                    theme::font(Weight::Regular, 11.5),
                    COLOR_TEXT_SECONDARY,
                );

                // Uploaded Date
                painter.text(
                    Pos2::new(row_rect.right() - 190.0, row_rect.center().y),
                    Align2::LEFT_CENTER,
                    &file.uploaded_date,
                    theme::font(Weight::Regular, 11.5),
                    COLOR_TEXT_MUTED,
                );

                // Row Action Buttons: Download, Rename, Move, Delete (shown on hover, focus, or selected)
                if hovered || is_selected {
                    render_row_actions(s_ui, row_rect, state, file);
                }

                cursor_y += row_h + 4.0;
            }

            s_ui.allocate_rect(Rect::from_min_size(rect.min, Vec2::new(row_w, cursor_y - rect.top())), Sense::hover());
        });
}

fn render_row_actions(
    ui: &mut Ui,
    row_rect: Rect,
    state: &mut CloudLibraryState,
    file: &CloudFile,
) {
    let painter = ui.painter().clone();
    let mut btn_x = row_rect.right() - 18.0;
    let actions = [("Del", "Delete"), ("Move", "Move"), ("Ren", "Rename"), ("Down", "Download")];

    for (short, action) in actions {
        let btn_rect = Rect::from_min_size(
            Pos2::new(btn_x - 24.0, row_rect.center().y - 12.0),
            Vec2::new(24.0, 24.0),
        );
        let resp = ui.interact(btn_rect, ui.id().with(format!("act_{action}_{}", file.id)), Sense::click());
        if resp.clicked() {
            match action {
                "Delete" => {
                    state.delete_dialog_file_ids = Some(vec![file.id.clone()]);
                }
                "Move" => {
                    state.move_dialog_file_ids = Some(vec![file.id.clone()]);
                }
                "Rename" => {
                    state.renaming_file_id = Some(file.id.clone());
                    state.rename_buffer = file.name.clone();
                }
                "Download" => {
                    println!("Download initiated for file: {}", file.name);
                }
                _ => {}
            }
        }

        let bg_fill = if resp.hovered() {
            COLOR_ELEVATED
        } else {
            COLOR_PANEL
        };
        painter.rect_filled(btn_rect, CornerRadius::same(5), bg_fill);
        painter.rect_stroke(
            btn_rect,
            CornerRadius::same(5),
            Stroke::new(1.0, COLOR_BORDER),
            StrokeKind::Inside,
        );

        let glyph = match action {
            "Download" => "↓",
            "Rename" => "✎",
            "Move" => "⇄",
            "Delete" => "✕",
            _ => short,
        };
        painter.text(
            btn_rect.center(),
            Align2::CENTER_CENTER,
            glyph,
            theme::font(Weight::Regular, 11.0),
            if resp.hovered() { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED },
        );

        btn_x -= 28.0;
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 9. FILE GRID (GRID VIEW)
// ─────────────────────────────────────────────────────────────────────────────

fn render_file_grid(
    ui: &mut Ui,
    rect: Rect,
    state: &mut CloudLibraryState,
    files: &[CloudFile],
) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );

    egui::ScrollArea::vertical()
        .id_salt("cloud_file_grid_scroll")
        .max_height(rect.height())
        .show(ui, |s_ui| {
            let card_w = 200.0;
            let card_h = 160.0;
            let gap = 16.0;
            let cols = ((rect.width() - 20.0) / (card_w + gap)).max(1.0) as usize;

            let mut cur_x = rect.left() + 16.0;
            let mut cur_y = rect.top() + 16.0;
            let mut col_idx = 0;

            for file in files {
                let card_rect = Rect::from_min_size(Pos2::new(cur_x, cur_y), Vec2::new(card_w, card_h));
                let is_selected = state.selected_file_ids.contains(&file.id);
                let card_resp = s_ui.interact(card_rect, s_ui.id().with(format!("grid_card_{}", file.id)), Sense::click());

                if card_resp.clicked() {
                    state.selected_file_ids.clear();
                    state.selected_file_ids.insert(file.id.clone());
                }

                let hovered = card_resp.hovered();
                let bg_fill = if is_selected {
                    COLOR_SELECTED_ROW
                } else if hovered {
                    COLOR_HOVER_ROW
                } else {
                    COLOR_INPUT
                };

                painter.rect_filled(card_rect, CornerRadius::same(8), bg_fill);
                painter.rect_stroke(
                    card_rect,
                    CornerRadius::same(8),
                    Stroke::new(1.0, if is_selected { COLOR_BORDER_STRONG } else { COLOR_BORDER }),
                    StrokeKind::Inside,
                );

                // 16:9 Thumbnail placeholder
                let thumb_h = card_w * (9.0 / 16.0);
                let thumb_rect = Rect::from_min_size(
                    Pos2::new(card_rect.left() + 6.0, card_rect.top() + 6.0),
                    Vec2::new(card_w - 12.0, thumb_h),
                );
                painter.rect_filled(thumb_rect, CornerRadius::same(5), COLOR_PANEL);
                draw_format_thumbnail(&painter, thumb_rect, file.format);

                // Card content: Name, size, format
                painter.text(
                    Pos2::new(card_rect.left() + 10.0, card_rect.top() + thumb_h + 14.0),
                    Align2::LEFT_TOP,
                    &file.name,
                    theme::font(Weight::Medium, 11.5),
                    COLOR_TEXT_PRIMARY,
                );

                let meta = format!("{} · {}", file.formatted_size(), file.format.as_str());
                painter.text(
                    Pos2::new(card_rect.left() + 10.0, card_rect.top() + thumb_h + 30.0),
                    Align2::LEFT_TOP,
                    &meta,
                    theme::font(Weight::Regular, 10.5),
                    COLOR_TEXT_MUTED,
                );

                // On hover, show row action buttons in top-right corner of card
                if hovered || is_selected {
                    let mut b_x = card_rect.right() - 8.0;
                    for action in ["✕", "✎", "↓"] {
                        let b_rect = Rect::from_min_size(
                            Pos2::new(b_x - 20.0, card_rect.top() + 8.0),
                            Vec2::new(20.0, 20.0),
                        );
                        let b_resp = s_ui.interact(b_rect, s_ui.id().with(format!("g_act_{action}_{}", file.id)), Sense::click());
                        if b_resp.clicked() {
                            match action {
                                "✕" => state.delete_dialog_file_ids = Some(vec![file.id.clone()]),
                                "✎" => {
                                    state.renaming_file_id = Some(file.id.clone());
                                    state.rename_buffer = file.name.clone();
                                }
                                "↓" => println!("Download: {}", file.name),
                                _ => {}
                            }
                        }
                        painter.rect_filled(b_rect, CornerRadius::same(4), COLOR_PANEL);
                        painter.text(b_rect.center(), Align2::CENTER_CENTER, action, theme::font(Weight::Regular, 10.0), COLOR_TEXT_PRIMARY);
                        b_x -= 24.0;
                    }
                }

                col_idx += 1;
                if col_idx >= cols {
                    col_idx = 0;
                    cur_x = rect.left() + 16.0;
                    cur_y += card_h + gap;
                } else {
                    cur_x += card_w + gap;
                }
            }

            s_ui.allocate_rect(Rect::from_min_size(rect.min, Vec2::new(rect.width(), cur_y + card_h - rect.top())), Sense::hover());
        });
}

// ─────────────────────────────────────────────────────────────────────────────
// 10. UPLOAD QUEUE PANEL
// ─────────────────────────────────────────────────────────────────────────────

fn render_upload_queue_panel(ui: &mut Ui, state: &mut CloudLibraryState) {
    let avail = ui.available_rect_before_wrap();
    let is_collapsed = state.queue_collapsed;
    let queue_count = state.storage.queue.len();

    let panel_h = if is_collapsed {
        32.0
    } else {
        (36.0 + (queue_count.max(1) as f32) * 44.0).min(180.0)
    };
    let panel_rect = Rect::from_min_size(avail.min, Vec2::new(avail.width(), panel_h));
    let painter = ui.painter().clone();

    // Neutral panel styling
    painter.rect_filled(panel_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        panel_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER),
        StrokeKind::Inside,
    );

    // Panel Header: Mono Label "UPLOAD QUEUE (N)" + collapse chevron + Clear Completed
    let label_str = format!("UPLOAD QUEUE ({queue_count})");
    painter.text(
        Pos2::new(panel_rect.left() + 14.0, panel_rect.top() + 16.0),
        Align2::LEFT_CENTER,
        &label_str,
        theme::font(Weight::SemiBold, 10.5),
        COLOR_TEXT_MUTED,
    );

    // Chevron collapse toggle
    let chev_str = if is_collapsed { "▲ Expand" } else { "▼ Collapse" };
    let chev_font = theme::font(Weight::Medium, 10.5);
    let chev_w = measure(ui, chev_str, &chev_font, COLOR_TEXT_MUTED) + 12.0;
    let chev_rect = Rect::from_min_size(
        Pos2::new(panel_rect.right() - chev_w - 10.0, panel_rect.top() + 4.0),
        Vec2::new(chev_w, 24.0),
    );
    let chev_resp = ui.interact(chev_rect, ui.id().with("queue_collapse_toggle"), Sense::click());
    if chev_resp.clicked() {
        state.queue_collapsed = !state.queue_collapsed;
    }
    painter.text(
        chev_rect.center(),
        Align2::CENTER_CENTER,
        chev_str,
        chev_font,
        if chev_resp.hovered() { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED },
    );

    // "Clear completed" button if there are completed items
    let has_completed = state.storage.queue.iter().any(|i| matches!(i.status, QueueStatus::Completed { .. }));
    if has_completed && !is_collapsed {
        let clr_w = 100.0;
        let clr_rect = Rect::from_min_size(
            Pos2::new(panel_rect.right() - chev_w - clr_w - 16.0, panel_rect.top() + 4.0),
            Vec2::new(clr_w, 24.0),
        );
        let clr_resp = ui.interact(clr_rect, ui.id().with("clear_completed_queue_btn"), Sense::click());
        if clr_resp.clicked() {
            state.storage.queue.retain(|i| !matches!(i.status, QueueStatus::Completed { .. }));
        }
        painter.text(
            clr_rect.center(),
            Align2::CENTER_CENTER,
            "Clear completed",
            theme::font(Weight::Regular, 10.5),
            if clr_resp.hovered() { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED },
        );
    }

    if is_collapsed {
        ui.allocate_rect(panel_rect, Sense::hover());
        return;
    }

    // Queue Item List
    let mut cursor_y = panel_rect.top() + 34.0;

    if state.storage.queue.is_empty() {
        // Empty state: "No uploads in progress."
        painter.text(
            Pos2::new(panel_rect.left() + 16.0, cursor_y + 12.0),
            Align2::LEFT_CENTER,
            "No uploads in progress.",
            theme::font(Weight::Regular, 12.0),
            COLOR_TEXT_MUTED,
        );
    } else {
        let mut to_cancel: Option<String> = None;
        let mut to_retry: Option<String> = None;
        let mut to_toggle_pause: Option<String> = None;

        for item in &state.storage.queue {
            let row_rect = Rect::from_min_size(
                Pos2::new(panel_rect.left() + 12.0, cursor_y),
                Vec2::new(panel_rect.width() - 24.0, 38.0),
            );

            match &item.status {
                QueueStatus::Uploading { progress, is_paused } => {
                    let pct = (*progress * 100.0) as u32;
                    let status_str = if *is_paused {
                        format!("{} · paused {}%", item.filename, pct)
                    } else {
                        format!("{} · uploading {}%", item.filename, pct)
                    };

                    painter.text(
                        Pos2::new(row_rect.left() + 4.0, row_rect.top() + 6.0),
                        Align2::LEFT_TOP,
                        &status_str,
                        theme::font(Weight::Medium, 12.0),
                        COLOR_TEXT_PRIMARY,
                    );

                    // 4px progress bar: white fill on #202020 track
                    let bar_w = (row_rect.width() - 200.0).max(80.0);
                    let bar_rect = Rect::from_min_size(
                        Pos2::new(row_rect.left() + 4.0, row_rect.top() + 24.0),
                        Vec2::new(bar_w, 4.0),
                    );
                    painter.rect_filled(bar_rect, CornerRadius::same(2), COLOR_TRACK);

                    let fill_w = bar_w * progress.clamp(0.0, 1.0);
                    let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 4.0));
                    painter.rect_filled(fill_rect, CornerRadius::same(2), Color32::WHITE);

                    // Buttons: Pause/Resume, Cancel
                    let p_label = if *is_paused { "Resume" } else { "Pause" };
                    let p_rect = Rect::from_min_size(
                        Pos2::new(row_rect.right() - 110.0, row_rect.center().y - 12.0),
                        Vec2::new(50.0, 24.0),
                    );
                    let p_resp = ui.interact(p_rect, ui.id().with(format!("pause_{}", item.id)), Sense::click());
                    if p_resp.clicked() {
                        to_toggle_pause = Some(item.id.clone());
                    }
                    painter.rect_filled(p_rect, CornerRadius::same(5), COLOR_ELEVATED);
                    painter.text(p_rect.center(), Align2::CENTER_CENTER, p_label, theme::font(Weight::Regular, 11.0), COLOR_TEXT_PRIMARY);

                    let c_rect = Rect::from_min_size(
                        Pos2::new(row_rect.right() - 54.0, row_rect.center().y - 12.0),
                        Vec2::new(50.0, 24.0),
                    );
                    let c_resp = ui.interact(c_rect, ui.id().with(format!("cancel_{}", item.id)), Sense::click());
                    if c_resp.clicked() {
                        to_cancel = Some(item.id.clone());
                    }
                    painter.rect_filled(c_rect, CornerRadius::same(5), COLOR_ELEVATED);
                    painter.text(c_rect.center(), Align2::CENTER_CENTER, "Cancel", theme::font(Weight::Regular, 11.0), COLOR_TEXT_MUTED);
                }
                QueueStatus::Failed(reason) => {
                    // Small 6px error dot (#E5736F) only, word "Failed" in primary text
                    let dot_center = Pos2::new(row_rect.left() + 8.0, row_rect.center().y);
                    painter.circle_filled(dot_center, 3.0, COLOR_ERROR_DOT);

                    let fail_str = format!("{} · Failed: {}", item.filename, reason.label());
                    painter.text(
                        Pos2::new(row_rect.left() + 20.0, row_rect.center().y),
                        Align2::LEFT_CENTER,
                        &fail_str,
                        theme::font(Weight::Medium, 12.0),
                        COLOR_TEXT_PRIMARY,
                    );

                    // Retry button (primary) & Cancel button
                    let r_rect = Rect::from_min_size(
                        Pos2::new(row_rect.right() - 110.0, row_rect.center().y - 12.0),
                        Vec2::new(50.0, 24.0),
                    );
                    let r_resp = ui.interact(r_rect, ui.id().with(format!("retry_{}", item.id)), Sense::click());
                    if r_resp.clicked() {
                        to_retry = Some(item.id.clone());
                    }
                    painter.rect_filled(r_rect, CornerRadius::same(5), COLOR_TEXT_PRIMARY);
                    painter.text(r_rect.center(), Align2::CENTER_CENTER, "Retry", theme::font(Weight::SemiBold, 11.0), Color32::from_rgb(0x0C, 0x0C, 0x0C));

                    let c_rect = Rect::from_min_size(
                        Pos2::new(row_rect.right() - 54.0, row_rect.center().y - 12.0),
                        Vec2::new(50.0, 24.0),
                    );
                    let c_resp = ui.interact(c_rect, ui.id().with(format!("cancel_fail_{}", item.id)), Sense::click());
                    if c_resp.clicked() {
                        to_cancel = Some(item.id.clone());
                    }
                    painter.rect_filled(c_rect, CornerRadius::same(5), COLOR_ELEVATED);
                    painter.text(c_rect.center(), Align2::CENTER_CENTER, "Cancel", theme::font(Weight::Regular, 11.0), COLOR_TEXT_MUTED);
                }
                QueueStatus::Completed { .. } => {
                    // Check icon & "Done"
                    let dot_center = Pos2::new(row_rect.left() + 8.0, row_rect.center().y);
                    painter.circle_filled(dot_center, 3.0, COLOR_SUCCESS_DOT);

                    let done_str = format!("{} · Done", item.filename);
                    painter.text(
                        Pos2::new(row_rect.left() + 20.0, row_rect.center().y),
                        Align2::LEFT_CENTER,
                        &done_str,
                        theme::font(Weight::Medium, 12.0),
                        COLOR_TEXT_PRIMARY,
                    );
                }
            }

            cursor_y += 40.0;
        }

        if let Some(id) = to_cancel {
            state.storage.queue.retain(|i| i.id != id);
        }
        if let Some(id) = to_retry {
            if let Some(item) = state.storage.queue.iter_mut().find(|i| i.id == id) {
                item.status = QueueStatus::Uploading {
                    progress: 0.10,
                    is_paused: false,
                };
            }
        }
        if let Some(id) = to_toggle_pause {
            if let Some(item) = state.storage.queue.iter_mut().find(|i| i.id == id) {
                if let QueueStatus::Uploading { is_paused, .. } = &mut item.status {
                    *is_paused = !*is_paused;
                }
            }
        }
    }

    ui.allocate_rect(panel_rect, Sense::hover());
}

// ─────────────────────────────────────────────────────────────────────────────
// 11. MODALS & DIALOGS
// ─────────────────────────────────────────────────────────────────────────────

fn render_delete_dialog(ui: &mut Ui, bounds: Rect, state: &mut CloudLibraryState) {
    let painter = ui.painter().clone();
    // Dim background backdrop
    painter.rect_filled(bounds, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 160));

    let dialog_w = 340.0;
    let dialog_h = 140.0;
    let dialog_rect = Rect::from_center_size(bounds.center(), Vec2::new(dialog_w, dialog_h));

    painter.rect_filled(dialog_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        dialog_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER_STRONG),
        StrokeKind::Inside,
    );

    let count = state.delete_dialog_file_ids.as_ref().map(|v| v.len()).unwrap_or(0);
    let title = format!("Delete {count} file(s)?");
    painter.text(
        Pos2::new(dialog_rect.left() + 20.0, dialog_rect.top() + 20.0),
        Align2::LEFT_TOP,
        &title,
        theme::font(Weight::SemiBold, 15.0),
        COLOR_TEXT_PRIMARY,
    );

    painter.text(
        Pos2::new(dialog_rect.left() + 20.0, dialog_rect.top() + 48.0),
        Align2::LEFT_TOP,
        "These files will be moved to Trash.",
        theme::font(Weight::Regular, 12.0),
        COLOR_TEXT_SECONDARY,
    );

    // Cancel & Confirm Buttons
    let c_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.right() - 170.0, dialog_rect.bottom() - 40.0),
        Vec2::new(70.0, 28.0),
    );
    let c_resp = ui.interact(c_rect, ui.id().with("del_cancel_btn"), Sense::click());
    if c_resp.clicked() {
        state.delete_dialog_file_ids = None;
    }
    painter.rect_filled(c_rect, CornerRadius::same(6), COLOR_ELEVATED);
    painter.text(c_rect.center(), Align2::CENTER_CENTER, "Cancel", theme::font(Weight::Medium, 12.0), COLOR_TEXT_PRIMARY);

    let d_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.right() - 90.0, dialog_rect.bottom() - 40.0),
        Vec2::new(70.0, 28.0),
    );
    let d_resp = ui.interact(d_rect, ui.id().with("del_confirm_btn"), Sense::click());
    if d_resp.clicked() {
        if let Some(ids) = state.delete_dialog_file_ids.take() {
            // Move files to trash
            for file in &mut state.storage.files {
                if ids.contains(&file.id) {
                    file.folder_id = "trash".into();
                }
            }
            for id in &ids {
                state.selected_file_ids.remove(id);
            }
            state.storage.recalculate_usage();
        }
    }
    painter.rect_filled(d_rect, CornerRadius::same(6), COLOR_TEXT_PRIMARY);
    painter.text(d_rect.center(), Align2::CENTER_CENTER, "Delete", theme::font(Weight::SemiBold, 12.0), Color32::from_rgb(0x0C, 0x0C, 0x0C));
}

fn render_move_dialog(ui: &mut Ui, bounds: Rect, state: &mut CloudLibraryState) {
    let painter = ui.painter().clone();
    painter.rect_filled(bounds, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 160));

    let dialog_w = 360.0;
    let dialog_h = 240.0;
    let dialog_rect = Rect::from_center_size(bounds.center(), Vec2::new(dialog_w, dialog_h));

    painter.rect_filled(dialog_rect, CornerRadius::same(10), COLOR_PANEL);
    painter.rect_stroke(
        dialog_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, COLOR_BORDER_STRONG),
        StrokeKind::Inside,
    );

    painter.text(
        Pos2::new(dialog_rect.left() + 20.0, dialog_rect.top() + 18.0),
        Align2::LEFT_TOP,
        "Move to folder",
        theme::font(Weight::SemiBold, 15.0),
        COLOR_TEXT_PRIMARY,
    );

    let mut list_y = dialog_rect.top() + 50.0;
    let folders = state.storage.folders.clone();
    for folder in &folders {
        if folder.id == "all" || folder.id == "trash" {
            continue;
        }
        let f_rect = Rect::from_min_size(
            Pos2::new(dialog_rect.left() + 20.0, list_y),
            Vec2::new(dialog_w - 40.0, 24.0),
        );
        let resp = ui.interact(f_rect, ui.id().with(format!("move_f_{}", folder.id)), Sense::click());
        if resp.clicked() {
            state.move_target_folder_id = folder.id.clone();
        }

        let is_sel = state.move_target_folder_id == folder.id;
        if is_sel || resp.hovered() {
            painter.rect_filled(f_rect, CornerRadius::same(4), COLOR_ELEVATED);
        }
        painter.text(
            Pos2::new(f_rect.left() + 8.0, f_rect.center().y),
            Align2::LEFT_CENTER,
            &folder.name,
            theme::font(Weight::Medium, 12.0),
            if is_sel { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_SECONDARY },
        );
        list_y += 28.0;
    }

    // Buttons
    let c_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.right() - 170.0, dialog_rect.bottom() - 38.0),
        Vec2::new(70.0, 26.0),
    );
    let c_resp = ui.interact(c_rect, ui.id().with("move_cancel_btn"), Sense::click());
    if c_resp.clicked() {
        state.move_dialog_file_ids = None;
    }
    painter.rect_filled(c_rect, CornerRadius::same(6), COLOR_ELEVATED);
    painter.text(c_rect.center(), Align2::CENTER_CENTER, "Cancel", theme::font(Weight::Medium, 12.0), COLOR_TEXT_PRIMARY);

    let m_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.right() - 90.0, dialog_rect.bottom() - 38.0),
        Vec2::new(70.0, 26.0),
    );
    let m_resp = ui.interact(m_rect, ui.id().with("move_confirm_btn"), Sense::click());
    if m_resp.clicked() {
        if let Some(ids) = state.move_dialog_file_ids.take() {
            let target_folder = state.move_target_folder_id.clone();
            for file in &mut state.storage.files {
                if ids.contains(&file.id) {
                    file.folder_id = target_folder.clone();
                }
            }
        }
    }
    painter.rect_filled(m_rect, CornerRadius::same(6), COLOR_TEXT_PRIMARY);
    painter.text(m_rect.center(), Align2::CENTER_CENTER, "Move", theme::font(Weight::SemiBold, 12.0), Color32::from_rgb(0x0C, 0x0C, 0x0C));
}

fn render_drag_drop_overlay(ui: &mut Ui, bounds: Rect, state: &CloudLibraryState) {
    let painter = ui.painter().clone();
    painter.rect_filled(bounds, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(12, 12, 12, 220));
    painter.rect_stroke(
        bounds.shrink(10.0),
        CornerRadius::same(12),
        Stroke::new(2.0, COLOR_BORDER_STRONG),
        StrokeKind::Inside,
    );

    let path_label = state.current_folder_path();
    let text = format!("Drop files to upload to {path_label}");
    painter.text(
        bounds.center(),
        Align2::CENTER_CENTER,
        &text,
        theme::font(Weight::SemiBold, 16.0),
        COLOR_TEXT_PRIMARY,
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 12. HELPERS & GLYPH PAINTERS
// ─────────────────────────────────────────────────────────────────────────────

fn get_filtered_files(state: &CloudLibraryState) -> Vec<CloudFile> {
    let query = state.search_query.to_lowercase();
    let sel_folder = &state.selected_folder_id;

    state
        .storage
        .files
        .iter()
        .filter(|file| {
            // Folder check
            if sel_folder == "all" {
                if file.folder_id == "trash" {
                    return false;
                }
            } else if sel_folder == "podcasts" {
                if file.folder_id != "podcasts" && file.folder_id != "podcasts_s1" && file.folder_id != "podcasts_s2" {
                    return false;
                }
            } else if &file.folder_id != sel_folder {
                return false;
            }

            // Search query check
            if !query.is_empty() && !file.name.to_lowercase().contains(&query) {
                return false;
            }

            // Category filter check
            match state.active_filter {
                FilterCategory::All => true,
                FilterCategory::Video => file.format.category() == "Video",
                FilterCategory::Audio => file.format.category() == "Audio",
                FilterCategory::Images => file.format.category() == "Images",
                FilterCategory::Projects => file.format.category() == "Projects",
            }
        })
        .cloned()
        .collect()
}

fn draw_folder_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
    let w = 13.0;
    let h = 10.0;
    let rect = Rect::from_center_size(center, Vec2::new(w, h));
    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.2, color), StrokeKind::Inside);
    painter.line_segment(
        [Pos2::new(rect.left() + 2.0, rect.top() - 2.0), Pos2::new(rect.left() + 6.0, rect.top() - 2.0)],
        Stroke::new(1.2, color),
    );
}

fn draw_list_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
    for dy in [-4.0, 0.0, 4.0] {
        painter.line_segment(
            [Pos2::new(center.x - 6.0, center.y + dy), Pos2::new(center.x + 6.0, center.y + dy)],
            Stroke::new(1.4, color),
        );
    }
}

fn draw_grid_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
    let size = 4.0;
    for (dx, dy) in [(-4.0, -4.0), (2.0, -4.0), (-4.0, 2.0), (2.0, 2.0)] {
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(center.x + dx, center.y + dy), Vec2::new(size, size)),
            CornerRadius::same(1),
            color,
        );
    }
}

fn draw_format_thumbnail(painter: &egui::Painter, rect: Rect, format: CloudFileFormat) {
    let center = rect.center();
    match format {
        CloudFileFormat::Mp4 | CloudFileFormat::Mov => {
            // Play triangle icon
            let p1 = Pos2::new(center.x - 4.0, center.y - 6.0);
            let p2 = Pos2::new(center.x - 4.0, center.y + 6.0);
            let p3 = Pos2::new(center.x + 6.0, center.y);
            painter.line_segment([p1, p2], Stroke::new(1.4, COLOR_TEXT_MUTED));
            painter.line_segment([p2, p3], Stroke::new(1.4, COLOR_TEXT_MUTED));
            painter.line_segment([p3, p1], Stroke::new(1.4, COLOR_TEXT_MUTED));
        }
        CloudFileFormat::Wav | CloudFileFormat::Mp3 => {
            // Audio wave lines
            for (dx, h) in [(-6.0, 4.0), (-2.0, 10.0), (2.0, 7.0), (6.0, 12.0)] {
                painter.line_segment(
                    [Pos2::new(center.x + dx, center.y - h * 0.5), Pos2::new(center.x + dx, center.y + h * 0.5)],
                    Stroke::new(1.4, COLOR_TEXT_MUTED),
                );
            }
        }
        CloudFileFormat::Png => {
            // Image mountain
            let r = Rect::from_center_size(center, Vec2::new(14.0, 12.0));
            painter.rect_stroke(r, CornerRadius::same(1), Stroke::new(1.2, COLOR_TEXT_MUTED), StrokeKind::Inside);
        }
        CloudFileFormat::Splic => {
            // Spark / star glyph
            painter.circle_filled(center, 3.5, COLOR_TEXT_MUTED);
        }
    }
}
