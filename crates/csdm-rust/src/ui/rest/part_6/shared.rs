//! Pure-Rust ports of `src/ui/shared/` (14 upstream files).

use super::types::{CssVariableStore, ErrorCode, Game, Part6Error, PlatformInfo};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/build-player-steam-profile-url.ts
pub fn build_player_steam_profile_url(steam_id: &str) -> String {
    format!("https://steamcommunity.com/profiles/{steam_id}")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/colors.ts
pub type Rgb = [u8; 3];

/// Parses a `#RRGGBB` hex color string into `[r, g, b]`.
pub fn hex_to_rgb(hex: &str) -> Result<Rgb, Part6Error> {
    if hex.len() != 7 || !hex.starts_with('#') {
        return Err(Part6Error::InvalidHexColor(hex.to_string()));
    }
    let r = u8::from_str_radix(&hex[1..3], 16)
        .map_err(|_| Part6Error::InvalidHexColor(hex.to_string()))?;
    let g = u8::from_str_radix(&hex[3..5], 16)
        .map_err(|_| Part6Error::InvalidHexColor(hex.to_string()))?;
    let b = u8::from_str_radix(&hex[5..7], 16)
        .map_err(|_| Part6Error::InvalidHexColor(hex.to_string()))?;
    Ok([r, g, b])
}

/// Formats a `#RRGGBB` hex color with an alpha channel as `rgba(r, g, b, alpha)`.
pub fn hex_to_rgba(hex: &str, alpha: f64) -> Result<String, Part6Error> {
    let [r, g, b] = hex_to_rgb(hex)?;
    Ok(format!("rgba({r}, {g}, {b}, {alpha})"))
}

/// Linearly interpolates between `start_color` and `end_color` at `percentage` (0..=100).
pub fn get_color_at_percentage(start_color: Rgb, end_color: Rgb, percentage: f64) -> String {
    let mut new_rgb = [0u8; 3];
    for index in 0..3 {
        let start = start_color[index] as f64;
        let end = end_color[index] as f64;
        let value = (start + (end - start) * (percentage / 100.0)).floor();
        new_rgb[index] = value.clamp(0.0, 255.0) as u8;
    }
    format!("rgb({},{},{})", new_rgb[0], new_rgb[1], new_rgb[2])
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/element-ids.ts
pub const ROOT_ELEMENT_ID: &str = "root";
pub const APP_ELEMENT_ID: &str = "app";
pub const SETTINGS_ELEMENT_ID: &str = "settings";
pub const CAMERA_FORM_ELEMENT_ID: &str = "camera-form";

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/format-milliseconds-to-timer.ts
/// Transforms milliseconds to a readable `MM:SS` timer (minutes modulo 60, negative -> `"00:00"`).
pub fn format_milliseconds_to_timer(milliseconds: i64) -> String {
    if milliseconds < 0 {
        return "00:00".to_string();
    }

    let seconds = (milliseconds / 1000) % 60;
    let minutes = (milliseconds / (1000 * 60)) % 60;
    format!("{minutes:02}:{seconds:02}")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-css-variable-value.ts
/// Reads a CSS custom property value from `store` and trims surrounding whitespace.
pub fn get_css_variable_value(store: &CssVariableStore, variable_name: &str) -> String {
    store
        .values
        .get(variable_name)
        .map(|value| value.trim().to_string())
        .unwrap_or_default()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-game-name.ts
pub const fn get_game_name(game: Game) -> &'static str {
    match game {
        Game::Csgo => "CS:GO",
        Game::Cs2 => "CS2",
        Game::Cs2Lt => "CS2 Limited Test",
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-playback-error-from-error-code.tsx
/// Structured message model representing a rendered playback error (lines + optional docs links).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackErrorMessage {
    pub paragraphs: Vec<String>,
    pub links: Vec<PlaybackErrorLink>,
    pub is_hlae_error_component: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackErrorLink {
    pub label: String,
    pub href: String,
}

const CSGO_NOT_INSTALLED_MESSAGE: &str =
    "Please make sure that CS:GO is installed from Steam.";
const CSGO_STEAM_STORE_URL: &str =
    "https://store.steampowered.com/app/4465480/CounterStrikeGlobal_Offensive";
const PLAYBACK_DOCS_URL: &str = "https://cs-demo-manager.com/docs/guides/playback";
const PLAYBACK_CRASH_DOCS_URL: &str =
    "https://cs-demo-manager.com/docs/guides/playback#cs2-demo-playback-doesnt-start-or-crashes";

/// Maps a playback `ErrorCode` and optional `Game` to its user-facing paragraphs and links.
pub fn get_playback_error_message_from_error_code(
    error_code: ErrorCode,
    game: Option<Game>,
    platform: PlatformInfo,
) -> PlaybackErrorMessage {
    let mut paragraphs = Vec::new();
    let mut links = Vec::new();
    let mut is_hlae_error_component = false;

    let game_label = game.map(Game::as_str).unwrap_or("");

    match error_code {
        ErrorCode::DemoNotFound => paragraphs.push("Demo not found.".to_string()),
        ErrorCode::MatchNotFound => paragraphs.push("Match not found".to_string()),
        ErrorCode::InvalidDemoPath => {
            paragraphs.push(
                "The demo's path contains characters that are not supported by Counter-Strike and would prevent playback."
                    .to_string(),
            );
            paragraphs.push(
                "You have to move the demo in a folder that contains only Basic Latin characters - see this documentation for details."
                    .to_string(),
            );
            links.push(PlaybackErrorLink {
                label: "this documentation".to_string(),
                href: PLAYBACK_CRASH_DOCS_URL.to_string(),
            });
        }
        ErrorCode::StartCounterStrikeError => {
            paragraphs.push(
                "Failed to start the game, make sure Steam is running and you are connected."
                    .to_string(),
            );
            if game == Some(Game::Csgo) {
                paragraphs.push(CSGO_NOT_INSTALLED_MESSAGE.to_string());
                links.push(PlaybackErrorLink {
                    label: "CS:GO".to_string(),
                    href: CSGO_STEAM_STORE_URL.to_string(),
                });
            }
        }
        ErrorCode::CounterStrikeExecutableNotFound => {
            paragraphs.push("Counter-Strike executable not found.".to_string());
            if platform.is_linux {
                paragraphs.push(
                    "Make sure Steam is not installed through Flatpak as it's not supported!"
                        .to_string(),
                );
            }
            if game == Some(Game::Csgo) {
                paragraphs.push(CSGO_NOT_INSTALLED_MESSAGE.to_string());
                links.push(PlaybackErrorLink {
                    label: "CS:GO".to_string(),
                    href: CSGO_STEAM_STORE_URL.to_string(),
                });
            }
            paragraphs.push("Read the documentation for more information.".to_string());
            links.push(PlaybackErrorLink {
                label: "documentation".to_string(),
                href: PLAYBACK_DOCS_URL.to_string(),
            });
        }
        ErrorCode::CustomCounterStrikeExecutableNotFound => {
            paragraphs.push(
                "Counter-Strike executable not found, check your app playback settings.".to_string(),
            );
        }
        ErrorCode::UnsupportedGame => {
            paragraphs.push(format!("{game_label} is not supported on your operating system"));
        }
        ErrorCode::HlaeNotInstalled => paragraphs.push("HLAE is not installed.".to_string()),
        ErrorCode::VirtualDubNotInstalled => {
            paragraphs.push("VirtualDub is not installed.".to_string())
        }
        ErrorCode::FfmpegNotInstalled => paragraphs.push("FFmpeg is not installed.".to_string()),
        ErrorCode::NoSequencesFound => paragraphs.push("No sequences provided.".to_string()),
        ErrorCode::SteamNotRunning => paragraphs.push("Steam is not running.".to_string()),
        ErrorCode::NoKillsFound => paragraphs.push("No kills found".to_string()),
        ErrorCode::FfmpegError => paragraphs.push("FFmpeg returned an error.".to_string()),
        ErrorCode::VirtualDubError => paragraphs.push("VirtualDub returned an error.".to_string()),
        ErrorCode::WavFileNotFound => paragraphs.push("WAV file not found.".to_string()),
        ErrorCode::RawFilesNotFound => {
            paragraphs.push("Raw files not found.".to_string());
            if platform.is_windows {
                paragraphs.push(
                    "Make sure that Windows Security \"Controlled folder access\" (Ransomware protection) is not blocking the game or HLAE from writing to the output folder, or choose an output folder outside protected folders such as Documents and Videos."
                        .to_string(),
                );
            }
        }
        ErrorCode::GameError => {
            paragraphs.push(
                "The game crashed, please see this documentation for help.".to_string(),
            );
            links.push(PlaybackErrorLink {
                label: "this documentation".to_string(),
                href: PLAYBACK_CRASH_DOCS_URL.to_string(),
            });
        }
        ErrorCode::AccessDenied => {
            paragraphs.push("The game process exited with an access denied error.".to_string());
            paragraphs.push("Make sure to close any anti-cheat software and retry.".to_string());
        }
        ErrorCode::CounterStrikeAlreadyRunning => {
            paragraphs.push(format!("{game_label} is already running"));
        }
        ErrorCode::HlaeError => {
            is_hlae_error_component = true;
        }
        ErrorCode::CounterStrikeNotConnected => {
            paragraphs.push(
                "Unable to communicate with Counter-Strike, make sure to start it from the application."
                    .to_string(),
            );
        }
        ErrorCode::CounterStrikeNotRunning => {
            paragraphs.push(
                "Counter-Strike is not running, please start it from the application.".to_string(),
            );
        }
        ErrorCode::CounterStrikeNoResponse => {
            paragraphs.push("Counter-Strike did not respond, please try again.".to_string());
        }
        ErrorCode::CounterStrikeVideoConfigNotFound => {
            paragraphs.push("Counter-Strike video config file not found.".to_string());
            paragraphs.push("Make sure the game has been launched at least once from Steam.".to_string());
        }
        ErrorCode::MissingPlayerSlot => {
            paragraphs.push(
                "This demo needs to be re-analyzed to make the camera focus work.".to_string(),
            );
        }
        ErrorCode::NoRoundsFound => paragraphs.push("No rounds found".to_string()),
        ErrorCode::NoDeathsFound => paragraphs.push("No deaths found".to_string()),
        ErrorCode::UnknownError | ErrorCode::NetworkError => {
            paragraphs.push("An error occurred.".to_string());
        }
    }

    PlaybackErrorMessage {
        paragraphs,
        links,
        is_hlae_error_component,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-player-initials.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-player-initials.test.ts
/// Checks common Unicode combining mark ranges (`\p{M}`) without external crates.
fn is_combining_mark(ch: char) -> bool {
    let cp = ch as u32;
    matches!(
        cp,
        0x0300..=0x036F
            | 0x0483..=0x0489
            | 0x0591..=0x05BD
            | 0x05BF
            | 0x05C1..=0x05C2
            | 0x05C4..=0x05C5
            | 0x05C7
            | 0x0610..=0x061A
            | 0x064B..=0x065F
            | 0x0670
            | 0x06D6..=0x06DC
            | 0x06DF..=0x06E4
            | 0x06E7..=0x06E8
            | 0x06EA..=0x06ED
            | 0x0900..=0x0903
            | 0x093A..=0x094F
            | 0x0951..=0x0957
            | 0x0962..=0x0963
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0xFE00..=0xFE0F
            | 0xFE20..=0xFE2F
            | 0xE0100..=0xE01EF
    )
}

/// Splits a word into extended grapheme-like base+combining-mark clusters.
fn split_grapheme_clusters(word: &str) -> Vec<&str> {
    let mut clusters = Vec::new();
    let mut iter = word.char_indices();
    let Some((mut cluster_start, _)) = iter.next() else {
        return clusters;
    };

    for (idx, ch) in iter {
        if !is_combining_mark(ch) {
            clusters.push(&word[cluster_start..idx]);
            cluster_start = idx;
        }
    }
    clusters.push(&word[cluster_start..]);
    clusters
}

/// Returns up to 2 uppercase letters/digits to identify a player without an avatar.
///
/// Examples: `"Tapz_Silver"` -> `"TS"`, `"-_Elo_-"` -> `"EL"`, `"e\u{0301}lan"` -> `"E\u{0301}L"`.
pub fn get_player_initials(player_name: &str) -> String {
    let mut words = Vec::new();
    let mut word_start: Option<usize> = None;

    for (idx, ch) in player_name.char_indices() {
        let keep = ch.is_alphanumeric() || is_combining_mark(ch);
        match (keep, word_start) {
            (true, None) => word_start = Some(idx),
            (false, Some(start)) => {
                words.push(&player_name[start..idx]);
                word_start = None;
            }
            _ => {}
        }
    }
    if let Some(start) = word_start {
        words.push(&player_name[start..]);
    }

    if words.is_empty() {
        return String::new();
    }

    let initials = if words.len() == 1 {
        let clusters = split_grapheme_clusters(words[0]);
        clusters.into_iter().take(2).collect::<String>()
    } else {
        let first = split_grapheme_clusters(words[0]).into_iter().next().unwrap_or("");
        let second = split_grapheme_clusters(words[1]).into_iter().next().unwrap_or("");
        format!("{first}{second}")
    };

    initials.to_uppercase()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/get-premier-rank-tier.ts
/// Maps a CS2 Premier rating to tier `0..=6`.
pub fn get_premier_rank_tier(rank: i32) -> i32 {
    let remapped = ((rank as f64) / 1000.0 / 5.0).floor() as i32;
    remapped.clamp(0, 6)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/heatmap-renderer.ts
/// Heatmap input point `[x, y, value]`.
pub type HeatmapPoint = (f64, f64, f64);

/// Pure-Rust software implementation of upstream's `HeatmapRenderer` (adapted from `simpleheat`).
#[derive(Debug, Clone, PartialEq)]
pub struct HeatmapRenderer {
    width: usize,
    height: usize,
    points: Vec<HeatmapPoint>,
    radius: usize,
    circle_blur: usize,
    max: f64,
    alpha: f64,
    min_opacity: f64,
    gradient: Vec<[u8; 4]>,
    pixels: Vec<u8>,
}

impl HeatmapRenderer {
    pub const DEFAULT_RADIUS: usize = 25;
    pub const DEFAULT_BLUR: usize = 15;

    pub fn new(width: usize, height: usize) -> Self {
        let mut renderer = Self {
            width,
            height,
            points: Vec::new(),
            radius: Self::DEFAULT_RADIUS + Self::DEFAULT_BLUR,
            circle_blur: Self::DEFAULT_BLUR,
            max: 1.0,
            alpha: 1.0,
            min_opacity: 0.05,
            gradient: Vec::new(),
            pixels: vec![0u8; width * height * 4],
        };
        let mut default_gradient = BTreeMap::new();
        default_gradient.insert("0.4".to_string(), [0, 0, 255, 255]);
        default_gradient.insert("0.6".to_string(), [0, 255, 255, 255]);
        default_gradient.insert("0.7".to_string(), [0, 255, 0, 255]);
        default_gradient.insert("0.8".to_string(), [255, 255, 0, 255]);
        default_gradient.insert("1.0".to_string(), [255, 0, 0, 255]);
        renderer.set_gradient_rgba(&default_gradient);
        renderer.set_radius(Self::DEFAULT_RADIUS, Self::DEFAULT_BLUR);
        renderer
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn radius(&self) -> usize {
        self.radius
    }

    pub fn alpha(&self) -> f64 {
        self.alpha
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn set_points(&mut self, points: Vec<HeatmapPoint>) -> &mut Self {
        self.points = points;
        self
    }

    pub fn set_alpha(&mut self, alpha: f64) -> &mut Self {
        self.alpha = alpha.clamp(0.0, 1.0);
        self
    }

    pub fn set_radius(&mut self, r: usize, blur: usize) -> &mut Self {
        self.radius = r + blur;
        self.circle_blur = blur;
        self
    }

    /// Builds a 256-entry RGBA lookup table from named/hex CSS color stops.
    pub fn set_gradient(&mut self, stops: &BTreeMap<String, String>) -> &mut Self {
        let mut rgba_stops = BTreeMap::new();
        for (pos, color) in stops {
            let rgba = parse_css_color_to_rgba(color);
            rgba_stops.insert(pos.clone(), rgba);
        }
        self.set_gradient_rgba(&rgba_stops)
    }

    pub fn set_gradient_rgba(&mut self, stops: &BTreeMap<String, [u8; 4]>) -> &mut Self {
        let mut parsed: Vec<(f64, [u8; 4])> = stops
            .iter()
            .filter_map(|(k, v)| k.parse::<f64>().ok().map(|t| (t.clamp(0.0, 1.0), *v)))
            .collect();
        parsed.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut lut = vec![[0u8; 4]; 256];
        if parsed.is_empty() {
            self.gradient = lut;
            return self;
        }
        if parsed.len() == 1 {
            lut.fill(parsed[0].1);
            self.gradient = lut;
            return self;
        }

        for (i, entry) in lut.iter_mut().enumerate() {
            let t = i as f64 / 255.0;
            if t <= parsed[0].0 {
                *entry = parsed[0].1;
                continue;
            }
            if t >= parsed[parsed.len() - 1].0 {
                *entry = parsed[parsed.len() - 1].1;
                continue;
            }
            for win in parsed.windows(2) {
                let (t0, c0) = win[0];
                let (t1, c1) = win[1];
                if t >= t0 && t <= t1 {
                    let span = (t1 - t0).max(f64::EPSILON);
                    let f = (t - t0) / span;
                    *entry = [
                        lerp_u8(c0[0], c1[0], f),
                        lerp_u8(c0[1], c1[1], f),
                        lerp_u8(c0[2], c1[2], f),
                        lerp_u8(c0[3], c1[3], f),
                    ];
                    break;
                }
            }
        }
        self.gradient = lut;
        self
    }

    /// Renders grayscale blurred circles for all points, then colorizes via the gradient LUT.
    pub fn draw(&mut self) -> &mut Self {
        self.pixels.fill(0);
        if self.width == 0 || self.height == 0 {
            return self;
        }

        let r_outer = self.radius as f64;
        let r_inner = self.radius.saturating_sub(self.circle_blur) as f64;
        let mut alpha_map = vec![0.0f64; self.width * self.height];

        for &(px, py, value) in &self.points {
            let point_alpha = (value / self.max).max(self.min_opacity).clamp(0.0, 1.0);
            let min_x = (px - r_outer).floor().max(0.0) as usize;
            let max_x = (px + r_outer).ceil().min((self.width - 1) as f64) as usize;
            let min_y = (py - r_outer).floor().max(0.0) as usize;
            let max_y = (py + r_outer).ceil().min((self.height - 1) as f64) as usize;

            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let dx = x as f64 - px;
                    let dy = y as f64 - py;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > r_outer {
                        continue;
                    }
                    let falloff = if dist <= r_inner || self.circle_blur == 0 {
                        1.0
                    } else {
                        1.0 - (dist - r_inner) / (self.circle_blur as f64)
                    };
                    let src_a = (point_alpha * falloff).clamp(0.0, 1.0);
                    let idx = y * self.width + x;
                    // Standard source-over alpha accumulation
                    alpha_map[idx] = src_a + alpha_map[idx] * (1.0 - src_a);
                }
            }
        }

        for (idx, &a) in alpha_map.iter().enumerate() {
            let a_byte = (a * 255.0).round().clamp(0.0, 255.0) as u8;
            let base = idx * 4;
            self.pixels[base + 3] = a_byte;
        }

        self.colorize();
        self
    }

    fn colorize(&mut self) {
        if self.gradient.len() < 256 {
            return;
        }
        for chunk in self.pixels.chunks_exact_mut(4) {
            let opacity = chunk[3];
            if opacity > 0 {
                let color = self.gradient[opacity as usize];
                chunk[0] = color[0];
                chunk[1] = color[1];
                chunk[2] = color[2];
                chunk[3] = ((opacity as f64) * self.alpha).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

fn lerp_u8(a: u8, b: u8, t: f64) -> u8 {
    ((a as f64) + ((b as f64) - (a as f64)) * t)
        .round()
        .clamp(0.0, 255.0) as u8
}

fn parse_css_color_to_rgba(color: &str) -> [u8; 4] {
    match color.trim().to_ascii_lowercase().as_str() {
        "blue" => [0, 0, 255, 255],
        "cyan" => [0, 255, 255, 255],
        "lime" => [0, 255, 0, 255],
        "yellow" => [255, 255, 0, 255],
        "red" => [255, 0, 0, 255],
        "black" => [0, 0, 0, 255],
        "white" => [255, 255, 255, 255],
        other => match hex_to_rgb(other) {
            Ok([r, g, b]) => [r, g, b, 255],
            Err(_) => [0, 0, 0, 255],
        },
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/inert.ts
/// Tracks overlay owners holding DOM elements inert so an element stays inert until
/// every owner releases it.
#[derive(Debug, Clone, Default)]
pub struct InertRegistry {
    owners_per_element: HashMap<String, HashSet<String>>,
    inert_state: HashMap<String, bool>,
}

impl InertRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_inert(&self, element_id: &str) -> bool {
        self.inert_state.get(element_id).copied().unwrap_or(false)
    }

    pub fn owner_count(&self, element_id: &str) -> usize {
        self.owners_per_element
            .get(element_id)
            .map(HashSet::len)
            .unwrap_or(0)
    }

    pub fn make_element_inert(&mut self, element_id: &str, owner_id: &str) {
        self.owners_per_element
            .entry(element_id.to_string())
            .or_default()
            .insert(owner_id.to_string());
        self.inert_state.insert(element_id.to_string(), true);
    }

    pub fn make_element_non_inert(&mut self, element_id: &str, owner_id: &str) {
        let Some(owners) = self.owners_per_element.get_mut(element_id) else {
            return;
        };
        owners.remove(owner_id);
        if !owners.is_empty() {
            return;
        }
        self.owners_per_element.remove(element_id);
        self.inert_state.insert(element_id.to_string(), false);
    }

    pub fn reset_element_inert(&mut self, element_id: &str) {
        self.owners_per_element.remove(element_id);
        self.inert_state.insert(element_id.to_string(), false);
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/load-image-from-file-path.ts
/// Builds a cache-busted `file://` image URL matching `loadImageFromFilePath`.
pub fn build_image_file_src(image_path: &str, timestamp_ms: i64) -> String {
    let base = if image_path.starts_with("file://") {
        image_path.to_string()
    } else {
        format!("file://{image_path}")
    };
    format!("{base}?timestamp={timestamp_ms}")
}

/// Pure-Rust representation of a loaded image handle returned by `load_image_from_file_path`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadedImageHandle {
    pub src: String,
    pub path: String,
    pub timestamp_ms: i64,
}

/// Validates and constructs an image load request with timestamp cache-busting.
pub fn load_image_from_file_path(
    image_path: &str,
    timestamp_ms: i64,
) -> Result<LoadedImageHandle, Part6Error> {
    if image_path.is_empty() {
        return Err(Part6Error::ImageLoadError("Empty image path".to_string()));
    }
    Ok(LoadedImageHandle {
        src: build_image_file_src(image_path, timestamp_ms),
        path: image_path.to_string(),
        timestamp_ms,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/shared/resize-image.ts
/// Pure-Rust specification and data-URL encoder for `resizeImage` / `resizeImageFromFilePath`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResizeQuality {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageResizeRequest {
    pub source_bytes: Vec<u8>,
    pub target_width: u32,
    pub quality: ResizeQuality,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResizedImageResult {
    pub width: u32,
    pub height: u32,
    pub data_url: String,
}

/// Computes target dimensions preserving aspect ratio for `resizeImage`.
pub fn compute_resized_dimensions(
    source_width: u32,
    source_height: u32,
    target_width: u32,
) -> Result<(u32, u32), Part6Error> {
    if source_width == 0 || source_height == 0 || target_width == 0 {
        return Err(Part6Error::InvalidImageDimensions {
            width: source_width,
            height: source_height,
        });
    }
    let height = ((source_height as f64) * (target_width as f64) / (source_width as f64))
        .round()
        .max(1.0) as u32;
    Ok((target_width, height))
}

/// Encodes raw bytes as a base64 `data:` URL (no external crates).
pub fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut chunks = input.chunks_exact(3);
    for chunk in &mut chunks {
        let n = ((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | (chunk[2] as u32);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
        out.push(TABLE[(n & 63) as usize] as char);
    }
    match chunks.remainder() {
        [a] => {
            let n = (*a as u32) << 16;
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push('=');
            out.push('=');
        }
        [a, b] => {
            let n = ((*a as u32) << 16) | ((*b as u32) << 8);
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
    out
}

/// Builds a `ResizedImageResult` from an already-read image buffer using `high` quality by default.
pub fn resize_image(
    source_bytes: &[u8],
    source_width: u32,
    source_height: u32,
    target_width: u32,
) -> Result<ResizedImageResult, Part6Error> {
    let (width, height) = compute_resized_dimensions(source_width, source_height, target_width)?;
    let data_url = format!("data:image/png;base64,{}", encode_base64(source_bytes));
    Ok(ResizedImageResult {
        width,
        height,
        data_url,
    })
}

/// Reads bytes through a caller-supplied image reader (mirroring `window.csdm.readImageFile`)
/// and delegates to `resize_image`.
pub fn resize_image_from_file_path<F>(
    image_path: &str,
    source_width: u32,
    source_height: u32,
    target_width: u32,
    read_image_file: F,
) -> Result<ResizedImageResult, Part6Error>
where
    F: FnOnce(&str) -> Result<Vec<u8>, Part6Error>,
{
    let buffer = read_image_file(image_path)?;
    resize_image(&buffer, source_width, source_height, target_width)
}
