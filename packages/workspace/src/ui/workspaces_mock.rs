//! Typed mock data for Splic Desktop Workspaces and Templates.
//!
//! Provides workspace definitions (FilmCraft, EffectCraft) with metadata,
//! feature lines, shortcut keys, and templates for project creation.

use egui::TextureHandle;
use crate::theme::BrandAssets;

/// A template that can be used to start a new project within a workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WorkspaceTemplate {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) workspace_id: &'static str,
}

/// Visual icon kind for workspace cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkspaceIcon {
    Play,
    NodeDiamond,
}

/// A workspace choice available in the New Project screen.
#[derive(Debug, Clone)]
pub(crate) struct WorkspaceItem {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
    pub(crate) feature_line: &'static str,
    pub(crate) shortcut_key: &'static str,
    pub(crate) icon: WorkspaceIcon,
    pub(crate) templates: Vec<WorkspaceTemplate>,
}

impl WorkspaceItem {
    /// Retrieve the cover texture handle for this workspace from brand assets.
    pub(crate) fn thumbnail<'a>(&self, assets: &'a BrandAssets) -> &'a TextureHandle {
        match self.id {
            "filmcraft" => &assets.filmcraft_thumbnail,
            "effectcraft" => &assets.effectcraft_thumbnail,
            _ => &assets.filmcraft_thumbnail,
        }
    }
}

/// Returns the list of active workspaces for the New Project screen.
/// TWO cards only: FilmCraft and EffectCraft. (LightCraft is intentionally removed for now).
/// Adding a third workspace later is simply one new entry in this array.
pub(crate) fn default_workspaces() -> Vec<WorkspaceItem> {
    vec![
        WorkspaceItem {
            id: "filmcraft",
            name: "FilmCraft",
            description: "Create and edit videos.",
            feature_line: "Timeline · Multi-track · Cuts, audio, export",
            shortcut_key: "1",
            icon: WorkspaceIcon::Play,
            templates: vec![
                WorkspaceTemplate {
                    id: "podcast-episode",
                    name: "Podcast Episode",
                    workspace_id: "filmcraft",
                },
                WorkspaceTemplate {
                    id: "interview-cut",
                    name: "Interview Cut",
                    workspace_id: "filmcraft",
                },
                WorkspaceTemplate {
                    id: "vlog-starter",
                    name: "Vlog Starter",
                    workspace_id: "filmcraft",
                },
            ],
        },
        WorkspaceItem {
            id: "effectcraft",
            name: "EffectCraft",
            description: "Create motion graphics and visual effects.",
            feature_line: "Node graph · Keyframes · Compositing",
            shortcut_key: "2",
            icon: WorkspaceIcon::NodeDiamond,
            templates: vec![
                WorkspaceTemplate {
                    id: "lower-thirds-pack",
                    name: "Lower Thirds Pack",
                    workspace_id: "effectcraft",
                },
                WorkspaceTemplate {
                    id: "title-sequence",
                    name: "Title Sequence",
                    workspace_id: "effectcraft",
                },
                WorkspaceTemplate {
                    id: "glitch-transitions",
                    name: "Glitch Transitions",
                    workspace_id: "effectcraft",
                },
            ],
        },
    ]
}
