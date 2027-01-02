// Ported from: rust-candidate/ported/use-charts-colors.ts
// Ported from: rust-candidate/ported/ds-icons.tsx
// Ported from: rust-candidate/ported/brand-about.tsx
// Ported from: rust-candidate/ported/brand-title-bar.tsx
// Ported from: rust-candidate/ported/shortcuts-dialog.tsx
// Ported from: rust-candidate/ported/entry.ts
// Ported from: rust-candidate/ported/error-boundary.tsx
// Ported from: rust-candidate/ported/left-bar.tsx

use serde::{Deserialize, Serialize};

/// Canonical DemoStrike application title enforced by `entry.ts`.
pub const APP_TITLE: &str = "DemoStrike";

/// Theme mode supported by DemoStrike (Spotify-Dark default + Neutral Light).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

/// Complete PWDS Spotify-Dark + Strike Orange / Neutral Light semantic palette.
/// Pure neutral matte charcoal (`R == G == B`, zero blue/navy/purple tint) in Dark mode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeTokens {
    pub mode: ThemeMode,
    pub color_ct: &'static str,
    pub color_terro: &'static str,
    pub overlay_color: &'static str,

    // Surface & background hierarchy
    pub bg_frame: &'static str,
    pub bg_stage: &'static str,
    pub bg_canvas: &'static str,
    pub bg_rail: &'static str,
    pub bg_surface: &'static str,
    pub bg_panel: &'static str,
    pub bg_control: &'static str,
    pub bg_tile: &'static str,
    pub bg_hover: &'static str,
    pub bg_table_head: &'static str,
    pub bg_input: &'static str,
    pub border: &'static str,
    pub border_strong: &'static str,

    // Neutral gray scale (gray-50..gray-900)
    pub gray_50: &'static str,
    pub gray_75: &'static str,
    pub gray_100: &'static str,
    pub gray_200: &'static str,
    pub gray_300: &'static str,
    pub gray_400: &'static str,
    pub gray_500: &'static str,
    pub gray_600: &'static str,
    pub gray_700: &'static str,
    pub gray_800: &'static str,
    pub gray_900: &'static str,

    // Typography hierarchy
    pub text_primary: &'static str,
    pub text_body: &'static str,
    pub text_muted: &'static str,
    pub text_subtle: &'static str,
    pub text_icon: &'static str,

    // PWDS Strike Orange accent tokens
    pub accent: &'static str,
    pub accent_hover: &'static str,
    pub accent_active: &'static str,
    pub accent_ink: &'static str,
    pub accent_text: &'static str,
    pub accent_text_hover: &'static str,
    pub accent_soft: &'static str,
    pub accent_border: &'static str,
    pub orange_400: &'static str,
    pub orange_500: &'static str,
    pub orange_600: &'static str,
    pub orange_700: &'static str,

    // Links & semantic status
    pub link: &'static str,
    pub link_hover: &'static str,
    pub ok_bg: &'static str,
    pub ok_border: &'static str,
    pub ok_text: &'static str,
    pub warn_bg: &'static str,
    pub warn_border: &'static str,
    pub warn_text: &'static str,
    pub err_bg: &'static str,
    pub err_border: &'static str,
    pub err_text: &'static str,
    pub green_700: &'static str,
    pub red_700: &'static str,

    // Layout metrics
    pub title_bar_height_px: u16,
    pub table_row_height_px: u16,
    pub left_bar_width_px: u16,
}

/// Spotify Matte Neutral Dark + PWDS Strike Orange theme (default).
pub const SPOTIFY_DARK_THEME: ThemeTokens = ThemeTokens {
    mode: ThemeMode::Dark,
    color_ct: "#60A5FA",
    color_terro: "#F59E0B",
    overlay_color: "rgba(0, 0, 0, 0.72)",

    bg_frame: "#000000",
    bg_stage: "#000000",
    bg_canvas: "#121212",
    bg_rail: "#181818",
    bg_surface: "#181818",
    bg_panel: "#181818",
    bg_control: "#242424",
    bg_tile: "#242424",
    bg_hover: "#282828",
    bg_table_head: "#181818",
    bg_input: "#242424",
    border: "#2A2A2A",
    border_strong: "#333333",

    gray_50: "#121212",
    gray_75: "#181818",
    gray_100: "#181818",
    gray_200: "#282828",
    gray_300: "#2A2A2A",
    gray_400: "#333333",
    gray_500: "#727272",
    gray_600: "#9A9A9A",
    gray_700: "#B3B3B3",
    gray_800: "#E5E5E5",
    gray_900: "#FFFFFF",

    text_primary: "#FFFFFF",
    text_body: "#E5E5E5",
    text_muted: "#B3B3B3",
    text_subtle: "#727272",
    text_icon: "#B3B3B3",

    accent: "#F97316",
    accent_hover: "#FB923C",
    accent_active: "#EA580C",
    accent_ink: "#000000",
    accent_text: "#FB923C",
    accent_text_hover: "#FDBA74",
    accent_soft: "rgba(249, 115, 22, 0.16)",
    accent_border: "rgba(249, 115, 22, 0.45)",
    orange_400: "#FB923C",
    orange_500: "#F97316",
    orange_600: "#EA580C",
    orange_700: "#C2410C",

    link: "#FB923C",
    link_hover: "#FDBA74",
    ok_bg: "rgba(16, 185, 129, 0.13)",
    ok_border: "rgba(16, 185, 129, 0.4)",
    ok_text: "#6EE7B7",
    warn_bg: "rgba(245, 158, 11, 0.14)",
    warn_border: "rgba(245, 158, 11, 0.42)",
    warn_text: "#FCD34D",
    err_bg: "rgba(239, 68, 68, 0.14)",
    err_border: "rgba(239, 68, 68, 0.42)",
    err_text: "#FCA5A5",
    green_700: "#047857",
    red_700: "#DC2626",

    title_bar_height_px: 40,
    table_row_height_px: 38,
    left_bar_width_px: 72,
};

/// Crisp Neutral Light + AA-calibrated Strike Orange theme.
pub const NEUTRAL_LIGHT_THEME: ThemeTokens = ThemeTokens {
    mode: ThemeMode::Light,
    color_ct: "#1D4ED8",
    color_terro: "#B45309",
    overlay_color: "rgba(0, 0, 0, 0.45)",

    bg_frame: "#FFFFFF",
    bg_stage: "#121212",
    bg_canvas: "#F7F7F7",
    bg_rail: "#F2F2F2",
    bg_surface: "#FFFFFF",
    bg_panel: "#F5F5F5",
    bg_control: "#FFFFFF",
    bg_tile: "#F2F2F2",
    bg_hover: "#E5E5E5",
    bg_table_head: "#F2F2F2",
    bg_input: "#FFFFFF",
    border: "#D4D4D4",
    border_strong: "#A3A3A3",

    gray_50: "#F7F7F7",
    gray_75: "#F2F2F2",
    gray_100: "#FFFFFF",
    gray_200: "#E5E5E5",
    gray_300: "#D4D4D4",
    gray_400: "#A3A3A3",
    gray_500: "#737373",
    gray_600: "#525252",
    gray_700: "#404040",
    gray_800: "#242424",
    gray_900: "#121212",

    text_primary: "#121212",
    text_body: "#242424",
    text_muted: "#525252",
    text_subtle: "#737373",
    text_icon: "#525252",

    accent: "#F97316",
    accent_hover: "#EA580C",
    accent_active: "#C2410C",
    accent_ink: "#000000",
    accent_text: "#9A3412",
    accent_text_hover: "#7C2D12",
    accent_soft: "rgba(249, 115, 22, 0.12)",
    accent_border: "rgba(154, 52, 18, 0.42)",
    orange_400: "#EA580C",
    orange_500: "#C2410C",
    orange_600: "#9A3412",
    orange_700: "#7C2D12",

    link: "#9A3412",
    link_hover: "#7C2D12",
    ok_bg: "rgba(4, 120, 87, 0.1)",
    ok_border: "rgba(4, 120, 87, 0.35)",
    ok_text: "#065F46",
    warn_bg: "rgba(180, 83, 9, 0.12)",
    warn_border: "rgba(180, 83, 9, 0.4)",
    warn_text: "#92400E",
    err_bg: "rgba(185, 28, 28, 0.1)",
    err_border: "rgba(185, 28, 28, 0.35)",
    err_text: "#991B1B",
    green_700: "#064E3B",
    red_700: "#7F1D1D",

    title_bar_height_px: 40,
    table_row_height_px: 38,
    left_bar_width_px: 72,
};

pub fn theme_tokens(mode: ThemeMode) -> &'static ThemeTokens {
    match mode {
        ThemeMode::Dark => &SPOTIFY_DARK_THEME,
        ThemeMode::Light => &NEUTRAL_LIGHT_THEME,
    }
}

/// Ported from `use-charts-colors.ts`: PWDS Spotify-Dark + Strike Orange chart palette.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartColors {
    pub label_text_color: String,
    pub legend_text_color: String,
    pub title_text_color: String,
    pub tooltip_background_color: String,
    pub tooltip_text_color: String,
    pub tooltip_border_color: String,
    pub series_background_color: String,
    pub axis_color: String,
    pub split_line_color: String,
    pub mark_line_color: String,
    pub red_color: String,
    pub green_color: String,
    pub accent_color: String,
    pub team_a: String,
    pub team_b: String,
}

impl ChartColors {
    pub fn for_theme(mode: ThemeMode) -> Self {
        let t = theme_tokens(mode);
        let accent = t.orange_500.to_string();
        Self {
            label_text_color: t.gray_800.to_string(),
            legend_text_color: t.gray_800.to_string(),
            title_text_color: t.gray_800.to_string(),
            tooltip_background_color: t.gray_75.to_string(),
            tooltip_text_color: t.gray_800.to_string(),
            tooltip_border_color: t.gray_300.to_string(),
            series_background_color: t.gray_300.to_string(),
            axis_color: t.gray_800.to_string(),
            split_line_color: t.gray_300.to_string(),
            mark_line_color: t.gray_400.to_string(),
            red_color: t.red_700.to_string(),
            green_color: t.green_700.to_string(),
            accent_color: accent.clone(),
            team_a: t.color_ct.to_string(),
            team_b: accent,
        }
    }
}

// ---------------------------------------------------------------------------
// Uniform 1.75px-stroke SVG icon descriptors (`ds-icons.tsx`)
// ---------------------------------------------------------------------------

pub const DS_ICON_VIEW_BOX: &str = "0 0 20 20";
pub const DS_ICON_STROKE_WIDTH: f32 = 1.75;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DsIconId {
    Refresh,
    ArrowRight,
    ArrowLeft,
    Star,
    Plus,
    Minus,
    Close,
    Check,
    Upload,
    Folder,
    Film,
    Sliders,
    Keyboard,
    Download,
    External,
    Minimize,
    Maximize,
    Restore,
    Matches,
    Players,
    Teams,
    Queue,
    Settings,
    Pinned,
    ChevronDown,
    Radar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DsIconDescriptor {
    pub id: DsIconId,
    pub component_name: &'static str,
    pub default_size: u16,
    pub supports_filled: bool,
    pub svg_markup: &'static str,
}

pub const DS_ICONS: &[DsIconDescriptor] = &[
    DsIconDescriptor {
        id: DsIconId::Refresh,
        component_name: "IconRefresh",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="M16.5 10a6.5 6.5 0 1 1-1.7-4.4" /><path d="M16.5 3.5v3.2h-3.2" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::ArrowRight,
        component_name: "IconArrowRight",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="M4 10h12" /><path d="M11.5 5.5 16 10l-4.5 4.5" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::ArrowLeft,
        component_name: "IconArrowLeft",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="M16 10H4" /><path d="M8.5 5.5 4 10l4.5 4.5" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Star,
        component_name: "IconStar",
        default_size: 14,
        supports_filled: true,
        svg_markup: r#"<path d="m10 2.5 2.3 4.7 5.2.7-3.75 3.65.88 5.2L10 14.3l-4.63 2.45.88-5.2L2.5 7.9l5.2-.7L10 2.5Z" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Plus,
        component_name: "IconPlus",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="M10 4.5v11" /><path d="M4.5 10h11" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Minus,
        component_name: "IconMinus",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="M4.5 10h11" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Close,
        component_name: "IconClose",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="m5 5 10 10" /><path d="M15 5 5 15" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Check,
        component_name: "IconCheck",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="m4.5 10.5 3.5 3.5 7.5-8" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Upload,
        component_name: "IconUpload",
        default_size: 15,
        supports_filled: false,
        svg_markup: r#"<path d="M10 13V4" /><path d="m6.2 7.8 3.8-3.8 3.8 3.8" /><path d="M3.5 13.5v2a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1v-2" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Folder,
        component_name: "IconFolder",
        default_size: 15,
        supports_filled: false,
        svg_markup: r#"<path d="M2.5 5.5a1.5 1.5 0 0 1 1.5-1.5h3.4l1.6 1.8H16a1.5 1.5 0 0 1 1.5 1.5v7.2a1.5 1.5 0 0 1-1.5 1.5H4a1.5 1.5 0 0 1-1.5-1.5V5.5Z" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Film,
        component_name: "IconFilm",
        default_size: 15,
        supports_filled: false,
        svg_markup: r#"<rect x="2.5" y="4" width="15" height="12" rx="1.8" /><path d="M6.5 4v12M13.5 4v12M2.5 8h4M13.5 8h4M2.5 12h4M13.5 12h4" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Sliders,
        component_name: "IconSliders",
        default_size: 15,
        supports_filled: false,
        svg_markup: r#"<path d="M3.5 5.5h13M3.5 10h13M3.5 14.5h13" /><circle cx="7" cy="5.5" r="1.5" fill="currentColor" /><circle cx="13" cy="10" r="1.5" fill="currentColor" /><circle cx="8.5" cy="14.5" r="1.5" fill="currentColor" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Keyboard,
        component_name: "IconKeyboard",
        default_size: 15,
        supports_filled: false,
        svg_markup: r#"<rect x="2.5" y="4.5" width="15" height="11" rx="2" /><path d="M5.5 8.5h1M9.5 8.5h1M13.5 8.5h1M6.5 12h7" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Download,
        component_name: "IconDownload",
        default_size: 15,
        supports_filled: false,
        svg_markup: r#"<path d="M10 3.5v9" /><path d="m6.2 8.7 3.8 3.8 3.8-3.8" /><path d="M3.5 15.5h13" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::External,
        component_name: "IconExternal",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="M11 3.5h5.5V9" /><path d="M16.5 3.5 9.5 10.5" /><path d="M14.5 12v3a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 15V7A1.5 1.5 0 0 1 5 5.5h3" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Minimize,
        component_name: "IconMinimize",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="M4 10h12" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Maximize,
        component_name: "IconMaximize",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<rect x="4" y="4" width="12" height="12" rx="1.2" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Restore,
        component_name: "IconRestore",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<rect x="3.5" y="6" width="10" height="10" rx="1.2" /><path d="M6.5 6V4.7A1.2 1.2 0 0 1 7.7 3.5h7.6a1.2 1.2 0 0 1 1.2 1.2v7.6a1.2 1.2 0 0 1-1.2 1.2H13.5" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Matches,
        component_name: "IconMatches",
        default_size: 18,
        supports_filled: false,
        svg_markup: r#"<rect x="3" y="4" width="14" height="13" rx="2" /><path d="M3 8.5h14M7 2.5v3M13 2.5v3" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Players,
        component_name: "IconPlayers",
        default_size: 18,
        supports_filled: false,
        svg_markup: r#"<circle cx="10" cy="6.8" r="3" /><path d="M4.2 16.5c.7-3 3-4.7 5.8-4.7s5.1 1.7 5.8 4.7" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Teams,
        component_name: "IconTeams",
        default_size: 18,
        supports_filled: false,
        svg_markup: r#"<circle cx="7.5" cy="7" r="2.5" /><circle cx="13.5" cy="7.5" r="2" /><path d="M3 16.5c.6-2.5 2.3-4 4.5-4s3.9 1.5 4.5 4" /><path d="M12.2 12.8c1.9.3 3.3 1.6 3.8 3.7" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Queue,
        component_name: "IconQueue",
        default_size: 18,
        supports_filled: false,
        svg_markup: r#"<path d="M4 5.5h12M4 10h9M4 14.5h6" /><path d="m13.5 13 1.5 1.5 2.5-3" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Settings,
        component_name: "IconSettings",
        default_size: 18,
        supports_filled: false,
        svg_markup: r#"<circle cx="10" cy="10" r="2.6" /><path d="M10 3v1.8M10 15.2V17M3 10h1.8M15.2 10H17M5.05 5.05l1.28 1.28M13.67 13.67l1.28 1.28M14.95 5.05l-1.28 1.28M6.33 13.67l-1.28 1.28" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Pinned,
        component_name: "IconPinned",
        default_size: 18,
        supports_filled: false,
        svg_markup: r#"<path d="M10 3.2 12 7.3l4.5.65-3.25 3.15.77 4.45L10 13.45 5.98 15.55l.77-4.45L3.5 7.95 8 7.3 10 3.2Z" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::ChevronDown,
        component_name: "IconChevronDown",
        default_size: 14,
        supports_filled: false,
        svg_markup: r#"<path d="m5.5 7.5 4.5 4.5 4.5-4.5" />"#,
    },
    DsIconDescriptor {
        id: DsIconId::Radar,
        component_name: "IconRadar",
        default_size: 15,
        supports_filled: false,
        svg_markup: r#"<circle cx="10" cy="10" r="7" /><circle cx="10" cy="10" r="3.5" /><path d="M10 10 15 5" />"#,
    },
];

pub fn icon_descriptor(id: DsIconId) -> &'static DsIconDescriptor {
    DS_ICONS
        .iter()
        .find(|d| d.id == id)
        .expect("every DsIconId is listed in DS_ICONS")
}

// ---------------------------------------------------------------------------
// Brand About & Open-Source Attribution (`brand-about.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInformation {
    pub name: String,
    pub version: String,
    pub platform: String,
    pub arch: String,
    pub os_version: String,
    pub electron_version: String,
    pub chrome_version: String,
    pub node_version: String,
}

impl Default for AppInformation {
    fn default() -> Self {
        Self {
            name: APP_TITLE.to_string(),
            version: "0.3.0".to_string(),
            platform: std::env::consts::OS.to_string(),
            arch: "x64".to_string(),
            os_version: String::new(),
            electron_version: "Tauri 2".to_string(),
            chrome_version: String::new(),
            node_version: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttributionEntry {
    pub author: &'static str,
    pub description: &'static str,
}

pub const OPEN_SOURCE_ATTRIBUTIONS: &[AttributionEntry] = &[
    AttributionEntry {
        author: "AkiVer",
        description: "CS Demo Manager UI foundation and 2D replay canvas architecture (MIT).",
    },
    AttributionEntry {
        author: "LaihoE",
        description: "Source 2 demo parsing research (demoparser2).",
    },
    AttributionEntry {
        author: "dtugend & advancedfx",
        description: "HLAE moviemaking and camera tooling.",
    },
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AboutViewModel {
    pub info: AppInformation,
    pub tagline: String,
    pub storage_label: String,
    pub editorial_handoff_label: String,
    pub copied: bool,
}

impl AboutViewModel {
    pub fn new(info: AppInformation) -> Self {
        Self {
            info,
            tagline: "Counter-Strike 2 local demo analyzer, CsThrowBack utility lab, supervised 3-take HLAE capture queue, and FilmStrike editorial handoff.".to_string(),
            storage_label: "Local SQLite WAL (100% offline)".to_string(),
            editorial_handoff_label: "FilmStrike (.fcproj) & DCN Catalog".to_string(),
            copied: false,
        }
    }

    pub fn diagnostics_lines(&self) -> Vec<String> {
        vec![
            format!("Application: {} {}", self.info.name, self.info.version),
            format!(
                "Runtime: {} ({} {})",
                self.info.electron_version, self.info.platform, self.info.arch
            ),
            "Storage: Local SQLite WAL (demostrike.sqlite)".to_string(),
            "Capture Pipeline: CsThrowBack 3-Take HLAE + FilmStrike Handoff".to_string(),
        ]
    }

    pub fn diagnostics_clipboard_text(&self) -> String {
        self.diagnostics_lines().join("\n")
    }
}

// ---------------------------------------------------------------------------
// Shortcuts Dialog (`shortcuts-dialog.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShortcutItem {
    pub keys: &'static [&'static str],
    pub label: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShortcutGroup {
    pub group: &'static str,
    pub items: &'static [ShortcutItem],
}

pub const SHORTCUT_GROUPS: &[ShortcutGroup] = &[
    ShortcutGroup {
        group: "Workspace navigation",
        items: &[
            ShortcutItem { keys: &["Ctrl", "1"], label: "Matches library" },
            ShortcutItem { keys: &["Ctrl", "2"], label: "Local demo folders" },
            ShortcutItem { keys: &["Ctrl", "3"], label: "Players directory" },
            ShortcutItem { keys: &["Ctrl", "4"], label: "Teams directory" },
            ShortcutItem { keys: &["Ctrl", "5"], label: "Import queue" },
            ShortcutItem { keys: &["Ctrl", "6"], label: "Capture queue" },
            ShortcutItem { keys: &["Alt", "Left / Right"], label: "Back / Forward in history" },
        ],
    },
    ShortcutGroup {
        group: "Studio actions",
        items: &[
            ShortcutItem { keys: &["Ctrl", ","], label: "Open Settings" },
            ShortcutItem { keys: &["?"], label: "Toggle keyboard shortcuts" },
            ShortcutItem { keys: &["Esc"], label: "Close dialog or settings overlay" },
        ],
    },
    ShortcutGroup {
        group: "2D Replay Viewer",
        items: &[
            ShortcutItem { keys: &["Space"], label: "Play / Pause replay" },
            ShortcutItem { keys: &["Left / Right"], label: "Decrease / Increase playback speed" },
            ShortcutItem { keys: &["N / P"], label: "Next / Previous round" },
        ],
    },
];

// ---------------------------------------------------------------------------
// TitleBar & Global Shortcuts (`brand-title-bar.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TitleBarShortcutAction {
    ToggleSettings,
    ToggleShortcuts,
    Navigate(&'static str),
    HistoryBack,
    HistoryForward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct KeyEventInput<'a> {
    pub key: &'a str,
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
    pub shift: bool,
    pub is_mac: bool,
    pub target_is_editable: bool,
}

pub fn is_editable_element_tag(tag_name: &str, is_content_editable: bool) -> bool {
    is_content_editable
        || matches!(
            tag_name.to_ascii_uppercase().as_str(),
            "INPUT" | "TEXTAREA" | "SELECT"
        )
}

pub fn resolve_title_bar_shortcut(input: KeyEventInput<'_>) -> Option<TitleBarShortcutAction> {
    let mod_key = if input.is_mac { input.meta } else { input.ctrl };
    if mod_key && input.key == "," {
        return Some(TitleBarShortcutAction::ToggleSettings);
    }
    if input.target_is_editable {
        return None;
    }
    if input.key == "?" && !input.ctrl && !input.meta && !input.alt {
        return Some(TitleBarShortcutAction::ToggleShortcuts);
    }
    if mod_key && !input.shift && !input.alt {
        let route = match input.key {
            "1" => Some("/matches"),
            "2" => Some("/demos"),
            "3" => Some("/players"),
            "4" => Some("/teams"),
            "5" => Some("/analyses"),
            "6" => Some("/videos"),
            _ => None,
        };
        if let Some(target) = route {
            return Some(TitleBarShortcutAction::Navigate(target));
        }
    }
    if input.alt && !input.ctrl && !input.meta {
        if input.key == "ArrowLeft" {
            return Some(TitleBarShortcutAction::HistoryBack);
        }
        if input.key == "ArrowRight" {
            return Some(TitleBarShortcutAction::HistoryForward);
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TitleBarState {
    pub database_connected: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub is_maximized: bool,
    pub show_shortcuts: bool,
    pub is_mac: bool,
}

impl TitleBarState {
    pub fn show_window_controls(&self) -> bool {
        !self.is_mac
    }

    pub fn toggle_maximize(&mut self) {
        self.is_maximized = !self.is_maximized;
    }

    pub fn toggle_shortcuts(&mut self) {
        self.show_shortcuts = !self.show_shortcuts;
    }
}

// ---------------------------------------------------------------------------
// Entry title guard (`entry.ts`) & Error Boundary (`error-boundary.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitleGuardState {
    pub current_title: String,
    pub enforced_count: u64,
}

impl Default for TitleGuardState {
    fn default() -> Self {
        Self {
            current_title: APP_TITLE.to_string(),
            enforced_count: 1,
        }
    }
}

impl TitleGuardState {
    pub fn enforce(&mut self, observed_title: &str) -> bool {
        if observed_title != APP_TITLE {
            self.current_title = APP_TITLE.to_string();
            self.enforced_count += 1;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBoundaryViewModel {
    pub heading: String,
    pub description: String,
    pub details: String,
    pub primary_route: &'static str,
}

impl ErrorBoundaryViewModel {
    pub fn from_error(details: impl Into<String>) -> Self {
        Self {
            heading: "Could not open this view".to_string(),
            description: "The workspace hit an unexpected error. Return to Matches or reload the workspace to recover.".to_string(),
            details: details.into(),
            primary_route: "/matches",
        }
    }
}

// ---------------------------------------------------------------------------
// Offline Studio Left Navigation Rail (`left-bar.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LeftBarRoute {
    PinnedPlayer,
    Matches,
    Demos,
    Players,
    Teams,
    Analyses,
    Videos,
    Settings,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftBarItem {
    pub id: LeftBarRoute,
    pub route_path: &'static str,
    pub label: &'static str,
    pub title: &'static str,
    pub icon: DsIconId,
    pub pinned_bottom: bool,
}

pub const LEFT_BAR_ITEMS: &[LeftBarItem] = &[
    LeftBarItem {
        id: LeftBarRoute::PinnedPlayer,
        route_path: "/pinned-player",
        label: "Pinned",
        title: "Pinned player",
        icon: DsIconId::Pinned,
        pinned_bottom: false,
    },
    LeftBarItem {
        id: LeftBarRoute::Matches,
        route_path: "/matches",
        label: "Matches",
        title: "Matches (Ctrl+1)",
        icon: DsIconId::Matches,
        pinned_bottom: false,
    },
    LeftBarItem {
        id: LeftBarRoute::Demos,
        route_path: "/demos",
        label: "Demos",
        title: "Local demo folders (Ctrl+2)",
        icon: DsIconId::Folder,
        pinned_bottom: false,
    },
    LeftBarItem {
        id: LeftBarRoute::Players,
        route_path: "/players",
        label: "Players",
        title: "Players (Ctrl+3)",
        icon: DsIconId::Players,
        pinned_bottom: false,
    },
    LeftBarItem {
        id: LeftBarRoute::Teams,
        route_path: "/teams",
        label: "Teams",
        title: "Teams (Ctrl+4)",
        icon: DsIconId::Teams,
        pinned_bottom: false,
    },
    LeftBarItem {
        id: LeftBarRoute::Analyses,
        route_path: "/analyses",
        label: "Imports",
        title: "Demo import queue (Ctrl+5)",
        icon: DsIconId::Queue,
        pinned_bottom: false,
    },
    LeftBarItem {
        id: LeftBarRoute::Videos,
        route_path: "/videos",
        label: "Capture",
        title: "Capture queue & FilmStrike (Ctrl+6)",
        icon: DsIconId::Film,
        pinned_bottom: false,
    },
    LeftBarItem {
        id: LeftBarRoute::Settings,
        route_path: "#settings",
        label: "Settings",
        title: "Settings (Ctrl+,)",
        icon: DsIconId::Settings,
        pinned_bottom: true,
    },
];

pub fn can_show_pinned_player_context_menu(pinned_player_steam_id: &str) -> bool {
    !pinned_player_steam_id.trim().is_empty()
}
