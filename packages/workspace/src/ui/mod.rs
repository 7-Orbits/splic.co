//! Rendering only: screens, components and layout.
//!
//! Nothing in here decides anything — the auth controller owns the state and
//! the screens render it. That keeps the visual layer replaceable and the
//! authentication layer testable. A screen never mutates state either: it
//! hands back an [`Action`] and the app module performs it.

mod auth_screen;
pub(crate) mod cloud_mock;
pub(crate) mod cloud_screen;
mod components;
mod dashboard_screen;
mod editor_screen;
pub(crate) mod new_project_screen;
pub(crate) mod plugins_screen;
pub(crate) mod profile_mock;
pub(crate) mod profile_screen;
mod workspace_screen;
pub(crate) mod workspaces_mock;

pub(crate) use auth_screen::AuthScreen;
pub(crate) use dashboard_screen::{DashboardScreen, DashboardState};
pub(crate) use editor_screen::EditorScreen;
pub(crate) use new_project_screen::{render_new_project_page, NewProjectPageState};
#[allow(unused_imports)]
pub(crate) use workspace_screen::WorkspaceScreen;
pub(crate) use workspaces_mock::{default_workspaces, WorkspaceItem, WorkspaceTemplate};

/// Something the user asked for while a screen was being drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    /// Start the Google sign-in flow.
    SignIn,
    /// Forget the local session and revoke it on the Gateway.
    SignOut,
    /// Open the FilmCraft screen (a placeholder until the editor lands).
    OpenEditor,
    /// Leave the editor placeholder.
    BackToWorkspace,
}
