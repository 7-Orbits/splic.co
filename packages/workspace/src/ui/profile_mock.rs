//! Typed mock data for the Splic Profile page and Settings.
//!
//! Provides initial user information, preferences, keyboard shortcuts,
//! usage stats, and billing records in local memory without backend calls.

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct UserProfileData {
    pub(crate) full_name: String,
    pub(crate) email: String,
    pub(crate) plan_name: String,
    pub(crate) avatar_letter: String,
}

#[derive(Debug, Clone)]
pub(crate) struct GeneralSettings {
    pub(crate) language: String,
    pub(crate) launch_on_startup: bool,
    pub(crate) default_export_folder: String,
    pub(crate) autosave_interval: String,
    pub(crate) default_framerate: String,
    pub(crate) timeline_zoom: String,
    pub(crate) snap_to_clips: bool,
    pub(crate) update_automatically: bool,
    pub(crate) update_channel: String,
}

#[derive(Debug, Clone)]
pub(crate) struct ShortcutItem {
    pub(crate) id: &'static str,
    pub(crate) action: &'static str,
    pub(crate) keys: String,
    pub(crate) default_keys: &'static str,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct UsageStat {
    pub(crate) feature: &'static str,
    pub(crate) tokens: u32,
    pub(crate) label: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct BillingInvoice {
    pub(crate) date: &'static str,
    pub(crate) amount: &'static str,
    pub(crate) status: &'static str,
}

/// Initial user profile details.
pub(crate) fn default_user_profile() -> UserProfileData {
    UserProfileData {
        full_name: "Full Name".into(),
        email: "name@email.com".into(),
        plan_name: "Standard".into(),
        avatar_letter: "C".into(),
    }
}

/// Initial application and editor preferences.
pub(crate) fn default_general_settings() -> GeneralSettings {
    GeneralSettings {
        language: "English".into(),
        launch_on_startup: false,
        default_export_folder: "~/Videos".into(),
        autosave_interval: "2 min".into(),
        default_framerate: "30 fps".into(),
        timeline_zoom: "100%".into(),
        snap_to_clips: true,
        update_automatically: true,
        update_channel: "Stable".into(),
    }
}

/// Default list of 10 mock keyboard shortcuts.
pub(crate) fn default_shortcuts() -> Vec<ShortcutItem> {
    vec![
        ShortcutItem {
            id: "split",
            action: "Split clip",
            keys: "S".into(),
            default_keys: "S",
        },
        ShortcutItem {
            id: "ripple_delete",
            action: "Ripple delete",
            keys: "Shift+Del".into(),
            default_keys: "Shift+Del",
        },
        ShortcutItem {
            id: "undo",
            action: "Undo",
            keys: "Ctrl+Z".into(),
            default_keys: "Ctrl+Z",
        },
        ShortcutItem {
            id: "redo",
            action: "Redo",
            keys: "Ctrl+Shift+Z".into(),
            default_keys: "Ctrl+Shift+Z",
        },
        ShortcutItem {
            id: "play_pause",
            action: "Play/Pause",
            keys: "Space".into(),
            default_keys: "Space",
        },
        ShortcutItem {
            id: "add_marker",
            action: "Add marker",
            keys: "M".into(),
            default_keys: "M",
        },
        ShortcutItem {
            id: "zoom_in",
            action: "Zoom in",
            keys: "Ctrl++".into(),
            default_keys: "Ctrl++",
        },
        ShortcutItem {
            id: "zoom_out",
            action: "Zoom out",
            keys: "Ctrl+-".into(),
            default_keys: "Ctrl+-",
        },
        ShortcutItem {
            id: "export",
            action: "Export",
            keys: "Ctrl+E".into(),
            default_keys: "Ctrl+E",
        },
        ShortcutItem {
            id: "open_plugins",
            action: "Open plugins",
            keys: "Ctrl+P".into(),
            default_keys: "Ctrl+P",
        },
    ]
}

/// Token usage figures: used, total, and breakdown by feature.
pub(crate) fn default_usage_stats() -> (u32, u32, Vec<UsageStat>) {
    (
        42_300,
        100_000,
        vec![
            UsageStat {
                feature: "Audio transcription",
                tokens: 18_200,
                label: "18,200 tokens",
            },
            UsageStat {
                feature: "Smart highlight detection",
                tokens: 14_500,
                label: "14,500 tokens",
            },
            UsageStat {
                feature: "Silence removal & pacing",
                tokens: 6_400,
                label: "6,400 tokens",
            },
            UsageStat {
                feature: "Splic Agent queries",
                tokens: 3_200,
                label: "3,200 tokens",
            },
        ],
    )
}

/// Mock billing invoices.
pub(crate) fn default_invoices() -> Vec<BillingInvoice> {
    vec![
        BillingInvoice {
            date: "Nov 1, 2026",
            amount: "$19.00",
            status: "Paid",
        },
        BillingInvoice {
            date: "Oct 1, 2026",
            amount: "$19.00",
            status: "Paid",
        },
        BillingInvoice {
            date: "Sep 1, 2026",
            amount: "$19.00",
            status: "Paid",
        },
    ]
}
