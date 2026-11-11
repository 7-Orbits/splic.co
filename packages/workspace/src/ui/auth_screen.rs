//! The first-launch sign-in screen matching the reference design:
//! Splic logo badge, centered headline and supporting copy, Google button,
//! terms of service and privacy policy note, and subtle bottom timeline ticks.

use egui::{Pos2, Rect, Ui, Vec2};

use super::components;
use super::Action;
use crate::auth::{AuthController, Phase};
use crate::theme::{self, BrandAssets, Weight};

pub(crate) struct AuthScreen;

impl AuthScreen {
    /// Draw the screen and report what the user asked for, if anything.
    pub(crate) fn show(ui: &mut Ui, assets: &BrandAssets, auth: &AuthController) -> Option<Action> {
        let bounds = ui.available_rect_before_wrap();
        let mut action = None;

        // Full-window subtle tonal background
        components::background_tonal_variation(ui.painter(), bounds);

        // Subtle decorative timeline ticks along the bottom edge
        components::bottom_timeline_ticks(ui.painter(), bounds);

        // Centered sign-in content group
        let col_width = (bounds.width() - 32.0).min(380.0).max(160.0);
        let content_height = 331.0;
        let top_margin = ((bounds.height() - content_height).max(20.0) * 0.45).round();

        let content_rect = Rect::from_min_size(
            Pos2::new(
                bounds.center().x - col_width * 0.5,
                bounds.top() + top_margin,
            ),
            Vec2::new(col_width, bounds.height() - top_margin),
        );

        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content_rect)
                .layout(egui::Layout::top_down(egui::Align::Center)),
        );

        // Splic logo badge (64x64)
        components::splic_logo_badge(&mut child_ui, assets, 64.0);
        child_ui.add_space(38.0);

        // Heading
        child_ui.vertical_centered(|ui| {
            ui.add(egui::Label::new(
                egui::RichText::new("Sign in to Splic")
                    .font(theme::font(Weight::SemiBold, 26.0))
                    .color(egui::Color32::from_rgb(244, 243, 240)),
            ));
        });
        child_ui.add_space(20.0);

        // Supporting description (2 lines)
        let desc =
            "Sign in to open your workspace and pick up\nwhere you left off with the Splic agent.";
        child_ui.vertical_centered(|ui| {
            ui.add(egui::Label::new(
                egui::RichText::new(desc)
                    .font(theme::font(Weight::Regular, 15.0))
                    .color(egui::Color32::from_rgb(155, 158, 166))
                    .line_height(Some(22.0)),
            ));
        });
        child_ui.add_space(40.0);

        // Google sign-in button
        let busy = auth.busy();
        let label = if busy {
            "Opening Google…"
        } else {
            "Continue with Google"
        };
        if components::google_button(&mut child_ui, assets, label, !busy).clicked() {
            action = Some(Action::SignIn);
        }
        child_ui.add_space(25.0);

        // Terms and privacy notice
        components::terms_and_privacy_notice(&mut child_ui);

        // If an error is present, display it underneath without disturbing initial layout
        if let Phase::Error(error) = auth.phase() {
            child_ui.add_space(16.0);
            components::error_panel(&mut child_ui, &error.copy());
        }

        action
    }
}
