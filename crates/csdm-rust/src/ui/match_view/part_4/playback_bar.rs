//! 2D viewer playback bar controls, timeline coordinate math, indicators, audio popover,
//! drawing palette, lower radar config, bomb damage legend, and settings descriptors.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/audio-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/audio-selector-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/bomb-damage-settings.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/bomb-exploded-indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/bomb-planted-indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/drawing-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/freezetime-end-indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/fullscreen-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/kill-indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/lower-radar-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/next-round-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/play-pause-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/playback-bar-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/playback-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/previous-round-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/setting-switch.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/settings-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/speed-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/timeline.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/playback-bar/vertical-slider.tsx

use super::bomb_damage::{to_rgba, BOMB_DAMAGE_BANDS, BOMB_DAMAGE_LETHAL_BAND};
use super::types::{
    get_team_color, get_time_elapsed_between_ticks, BombExploded, BombPlanted, DemoSource,
    ErrorCode, Kill, Round, ThemeName, Viewer2DSettings,
};
use super::viewer_state::{BombDamageModel, ViewerMode};
use serde::{Deserialize, Serialize};

pub const VIEWER_2D_DOCUMENTATION_URL: &str = "https://cs-demo-manager.com/docs/guides/2d-viewer";
pub const AUDIO_DOCS_URL: &str = "https://cs-demo-manager.com/docs/guides/2d-viewer#audio-playback";
pub const APPLE_ROSETTA_URL: &str = "https://support.apple.com/en-us/HT211861";

pub const SPEED_MIN: f64 = 0.5;
pub const SPEED_MAX: f64 = 4.0;
pub const SPEED_INTERVAL: f64 = 0.5;

pub const DRAWING_COLORS: [&str; 7] = [
    "#ffffff", "#ff0000", "#00ff00", "#0000ff", "#ffff00", "#ffa500", "#800080",
];
pub const DRAWING_SIZE_MIN: f64 = 1.0;
pub const DRAWING_SIZE_MAX: f64 = 10.0;

// ---------------------------------------------------------------------------
// audio-button.tsx & audio-selector-button.tsx
// ---------------------------------------------------------------------------

pub fn format_audio_time(time_in_seconds: f64) -> String {
    let clamped = time_in_seconds.max(0.0);
    let minutes = (clamped / 60.0).floor() as u64;
    let seconds = (clamped % 60.0).floor() as u64;
    format!("{minutes:02}:{seconds:02}")
}

pub fn waveform_colors(theme: ThemeName) -> (&'static str, &'static str) {
    match theme {
        ThemeName::Dark => ("#CCCCCC", "#333333"),
        ThemeName::Light => ("#333333", "#CCCCCC"),
    }
}

pub fn compute_audio_sync_time(current_tick: i32, tickrate: f64, audio_offset_seconds: f64) -> f64 {
    if tickrate <= 0.0 {
        return audio_offset_seconds;
    }
    current_tick as f64 / tickrate + audio_offset_seconds
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VoiceExportFeedback {
    Warning(String),
    Error(String),
}

pub fn classify_voice_export_error(
    demo_path: &str,
    error_code: ErrorCode,
) -> Option<VoiceExportFeedback> {
    let feedback = match error_code {
        ErrorCode::DemoNotFound => {
            VoiceExportFeedback::Warning(format!("Could not find the demo file: {demo_path}"))
        }
        ErrorCode::CsVoiceExtractorDecodingError => VoiceExportFeedback::Warning(format!(
            "There was a problem decoding the demo: {demo_path}"
        )),
        ErrorCode::CsVoiceExtractorNoVoiceDataFound => VoiceExportFeedback::Warning(format!(
            "No voice data was found in: {demo_path}"
        )),
        ErrorCode::CsVoiceExtractorParsingError => {
            VoiceExportFeedback::Warning(format!("Failed to parse demo: {demo_path}"))
        }
        ErrorCode::CsVoiceExtractorUnsupportedAudioCodec => VoiceExportFeedback::Warning(format!(
            "Unsupported audio format in: {demo_path}"
        )),
        ErrorCode::CsVoiceExtractorCreateAudioFileError => VoiceExportFeedback::Warning(format!(
            "Unable to create audio file for: {demo_path}"
        )),
        ErrorCode::CsVoiceExtractorInvalidArgs => {
            VoiceExportFeedback::Warning(format!("Invalid arguments provided for: {demo_path}"))
        }
        ErrorCode::CsVoiceExtractorLoadCsgoLibError => VoiceExportFeedback::Error(
            "Failed to load the Counter-Strike audio library.".to_string(),
        ),
        ErrorCode::CsVoiceExtractorOpenDemoError => {
            VoiceExportFeedback::Warning("Could not open the demo file.".to_string())
        }
        ErrorCode::CsVoiceExtractorMissingLibraryFiles => {
            VoiceExportFeedback::Error("Some required library files are missing.".to_string())
        }
        ErrorCode::CsVoiceExtractorUnsupportedDemoFormat => {
            VoiceExportFeedback::Warning("This demo format is not supported.".to_string())
        }
        ErrorCode::BadCpuType => VoiceExportFeedback::Error(format!(
            "Rosetta is required. Please install it from {APPLE_ROSETTA_URL}."
        )),
        ErrorCode::UnknownError => VoiceExportFeedback::Error("An error occurred.".to_string()),
        _ => return None,
    };
    Some(feedback)
}

pub fn show_valve_no_voice_warning(source: DemoSource) -> bool {
    source == DemoSource::Valve
}

// ---------------------------------------------------------------------------
// bomb-damage-settings.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDamageLegendEntry {
    pub color_rgba: String,
    pub dashed: bool,
    pub label: String,
}

pub fn build_bomb_damage_legend(model: BombDamageModel) -> Vec<BombDamageLegendEntry> {
    let mut items = vec![BombDamageLegendEntry {
        color_rgba: to_rgba(BOMB_DAMAGE_LETHAL_BAND.color, BOMB_DAMAGE_LETHAL_BAND.alpha),
        dashed: false,
        label: match model {
            BombDamageModel::Baked => "Kills a player at 100 HP".to_string(),
            BombDamageModel::Legacy => "Kills a player at 100 HP without armor".to_string(),
        },
    }];

    if model == BombDamageModel::Legacy {
        items.push(BombDamageLegendEntry {
            color_rgba: to_rgba(BOMB_DAMAGE_LETHAL_BAND.color, 0.9),
            dashed: true,
            label: "Kills a player at 100 HP with armor".to_string(),
        });
    }

    for (index, band) in BOMB_DAMAGE_BANDS.iter().skip(1).enumerate() {
        let min_damage = band.min_damage;
        let max_damage = BOMB_DAMAGE_BANDS[index].min_damage - 1;
        items.push(BombDamageLegendEntry {
            color_rgba: to_rgba(band.color, band.alpha),
            dashed: false,
            label: format!("{min_damage} to {max_damage} HP of damage"),
        });
    }

    items
}

// ---------------------------------------------------------------------------
// indicator.tsx / freezetime-end / bomb-planted / bomb-exploded / kill
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndicatorModel {
    pub left_x: f64,
    pub color: String,
    pub tooltip: String,
}

pub fn build_freezetime_end_indicator(
    round: &Round,
    tickrate: f64,
    left_x: f64,
) -> IndicatorModel {
    let time = get_time_elapsed_between_ticks(tickrate, round.start_tick, round.freezetime_end_tick);
    IndicatorModel {
        left_x,
        color: "#12805c".to_string(),
        tooltip: format!("{time} Freeze time ended"),
    }
}

pub fn build_bomb_exploded_indicator(
    round: &Round,
    tickrate: f64,
    bomb: &BombExploded,
    left_x: f64,
) -> IndicatorModel {
    let time = get_time_elapsed_between_ticks(tickrate, round.freezetime_end_tick, bomb.tick);
    IndicatorModel {
        left_x,
        color: "#c9252d".to_string(),
        tooltip: format!(
            "{time} Bomb planted by {} exploded at site {}",
            bomb.planter_name, bomb.site
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlantedIndicatorModel {
    pub site_block_width: f64,
    pub container_left_x: f64,
    pub site: String,
    pub indicator: IndicatorModel,
}

pub fn build_bomb_planted_indicator(
    round: &Round,
    tickrate: f64,
    bomb: &BombPlanted,
    left_x: f64,
) -> BombPlantedIndicatorModel {
    let site_block_width = 35.0;
    let center = site_block_width / 2.0;
    let time = get_time_elapsed_between_ticks(tickrate, round.freezetime_end_tick, bomb.tick);
    BombPlantedIndicatorModel {
        site_block_width,
        container_left_x: left_x - center,
        site: bomb.site.clone(),
        indicator: IndicatorModel {
            left_x: center,
            color: "#c9252d".to_string(),
            tooltip: format!(
                "{time} Bomb planted by {} at site {}",
                bomb.planter_name, bomb.site
            ),
        },
    }
}

pub fn build_kill_indicator(
    round: &Round,
    tickrate: f64,
    kill: &Kill,
    left_x: f64,
) -> IndicatorModel {
    let time = get_time_elapsed_between_ticks(tickrate, round.freezetime_end_tick, kill.tick);
    IndicatorModel {
        left_x,
        color: get_team_color(kill.victim_side).to_string(),
        tooltip: format!(
            "{time} {} killed {} ({})",
            kill.killer_name, kill.victim_name, kill.weapon_name
        ),
    }
}

// ---------------------------------------------------------------------------
// timeline.tsx
// ---------------------------------------------------------------------------

pub fn tick_to_playback_bar_x(tick: i32, round: &Round, timeline_width: f64) -> f64 {
    let span = (round.end_officially_tick - round.start_tick) as f64;
    if span <= 0.0 {
        return 0.0;
    }
    let elapsed_percent = (tick - round.start_tick) as f64 / span;
    timeline_width * elapsed_percent
}

pub fn playback_bar_x_to_tick(x_coordinate: f64, round: &Round, timeline_width: f64) -> i32 {
    if timeline_width <= 0.0 {
        return round.start_tick;
    }
    let playback_percent = (x_coordinate * 100.0) / timeline_width;
    let span = (round.end_officially_tick - round.start_tick) as f64;
    ((playback_percent * span) / 100.0 + round.start_tick as f64).floor() as i32
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineViewModel {
    pub elapsed_width: f64,
    pub freezetime_end: IndicatorModel,
    pub kills: Vec<IndicatorModel>,
    pub bomb_exploded: Option<IndicatorModel>,
    pub bomb_planted: Option<BombPlantedIndicatorModel>,
}

pub fn build_timeline_view_model(
    round: &Round,
    tickrate: f64,
    current_tick: i32,
    timeline_width: f64,
    kills: &[Kill],
    bomb_exploded: Option<&BombExploded>,
    bomb_planted: Option<&BombPlanted>,
) -> TimelineViewModel {
    TimelineViewModel {
        elapsed_width: tick_to_playback_bar_x(current_tick, round, timeline_width),
        freezetime_end: build_freezetime_end_indicator(
            round,
            tickrate,
            tick_to_playback_bar_x(round.freezetime_end_tick, round, timeline_width),
        ),
        kills: kills
            .iter()
            .map(|k| {
                build_kill_indicator(
                    round,
                    tickrate,
                    k,
                    tick_to_playback_bar_x(k.tick, round, timeline_width),
                )
            })
            .collect(),
        bomb_exploded: bomb_exploded.map(|b| {
            build_bomb_exploded_indicator(
                round,
                tickrate,
                b,
                tick_to_playback_bar_x(b.tick, round, timeline_width),
            )
        }),
        bomb_planted: bomb_planted.map(|b| {
            build_bomb_planted_indicator(
                round,
                tickrate,
                b,
                tick_to_playback_bar_x(b.tick, round, timeline_width),
            )
        }),
    }
}

// ---------------------------------------------------------------------------
// playback-bar buttons & controls
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerticalSliderProps {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackBarButtonProps {
    pub is_disabled: bool,
}

pub fn is_next_round_disabled(round_number: u32, total_rounds: usize) -> bool {
    (round_number as usize) > total_rounds.saturating_sub(1)
}

pub fn is_previous_round_disabled(round_number: u32) -> bool {
    round_number <= 1
}

pub fn step_speed_right(speed: f64) -> f64 {
    (speed + SPEED_INTERVAL).min(SPEED_MAX)
}

pub fn step_speed_left(speed: f64) -> f64 {
    (speed - SPEED_INTERVAL).max(SPEED_MIN)
}

pub fn format_speed_label(speed: f64) -> String {
    format!("{speed}x")
}

pub fn should_toggle_fullscreen_key(key: &str, ctrl_or_cmd: bool) -> bool {
    !ctrl_or_cmd && key == "f"
}

pub fn should_next_round_key(key: &str, ctrl_or_cmd: bool, is_disabled: bool) -> bool {
    !is_disabled && !ctrl_or_cmd && key == "n"
}

pub fn should_previous_round_key(key: &str, ctrl_or_cmd: bool, is_disabled: bool) -> bool {
    !is_disabled && !ctrl_or_cmd && key == "p"
}

pub fn play_pause_icon(is_playing: bool) -> &'static str {
    if is_playing { "pause" } else { "play" }
}

pub fn drawing_button_is_active(mode: ViewerMode) -> bool {
    mode == ViewerMode::Drawing
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LowerRadarRangeBounds {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
}

pub fn lower_radar_bounds(radar_size: f64) -> LowerRadarRangeBounds {
    LowerRadarRangeBounds {
        x_min: -radar_size,
        x_max: radar_size,
        y_min: -radar_size * 2.0,
        y_max: 0.0,
    }
}

pub fn is_lower_radar_button_visible(has_lower_radar_file_path: bool) -> bool {
    has_lower_radar_file_path
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingSwitchDescriptor {
    pub id: String,
    pub label: String,
    pub is_checked: bool,
}

pub fn build_settings_switches(settings: &Viewer2DSettings) -> Vec<SettingSwitchDescriptor> {
    vec![
        SettingSwitchDescriptor {
            id: "viewer-show-player-names".to_string(),
            label: "Player names".to_string(),
            is_checked: settings.show_player_names,
        },
        SettingSwitchDescriptor {
            id: "viewer-show-kills-feed".to_string(),
            label: "Kills feed".to_string(),
            is_checked: settings.show_kills_feed,
        },
        SettingSwitchDescriptor {
            id: "viewer-show-deaths".to_string(),
            label: "Death positions".to_string(),
            is_checked: settings.show_deaths,
        },
        SettingSwitchDescriptor {
            id: "viewer-show-shots".to_string(),
            label: "Shots".to_string(),
            is_checked: settings.show_shots,
        },
        SettingSwitchDescriptor {
            id: "viewer-show-chickens".to_string(),
            label: "Chickens".to_string(),
            is_checked: settings.show_chickens,
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackBarViewModel {
    pub has_audio: bool,
    pub speed_label: String,
    pub play_pause_icon: String,
    pub previous_round_disabled: bool,
    pub next_round_disabled: bool,
    pub drawing_active: bool,
    pub show_lower_radar_button: bool,
    pub documentation_url: String,
}

pub fn build_playback_bar_view_model(
    audio_bytes_len: usize,
    speed: f64,
    is_playing: bool,
    round_number: u32,
    total_rounds: usize,
    mode: ViewerMode,
    has_lower_radar_file_path: bool,
) -> PlaybackBarViewModel {
    PlaybackBarViewModel {
        has_audio: audio_bytes_len > 0,
        speed_label: format_speed_label(speed),
        play_pause_icon: play_pause_icon(is_playing).to_string(),
        previous_round_disabled: is_previous_round_disabled(round_number),
        next_round_disabled: is_next_round_disabled(round_number, total_rounds),
        drawing_active: drawing_button_is_active(mode),
        show_lower_radar_button: is_lower_radar_button_visible(has_lower_radar_file_path),
        documentation_url: VIEWER_2D_DOCUMENTATION_URL.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{TeamNumber, WeaponType};

    fn sample_round() -> Round {
        Round {
            number: 1,
            start_tick: 100,
            freezetime_end_tick: 164,
            end_officially_tick: 1100,
            team_a_side: TeamNumber::CT,
            team_b_side: TeamNumber::T,
            team_a_score: 0,
            team_b_score: 0,
            winner_side: None,
        }
    }

    #[test]
    fn timeline_math_and_indicators() {
        let round = sample_round();
        assert_eq!(tick_to_playback_bar_x(100, &round, 500.0), 0.0);
        assert_eq!(tick_to_playback_bar_x(600, &round, 500.0), 250.0);
        assert_eq!(playback_bar_x_to_tick(250.0, &round, 500.0), 600);

        let planted = BombPlanted {
            id: 1,
            tick: 804,
            site: "A".to_string(),
            planter_name: "p1".to_string(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let exploded = BombExploded {
            id: 1,
            tick: 1060,
            site: "A".to_string(),
            planter_name: "p1".to_string(),
        };
        let kills = vec![Kill {
            id: 7,
            tick: 228,
            round_number: 1,
            killer_steam_id: "1".to_string(),
            killer_name: "Alice".to_string(),
            killer_team_name: "CT".to_string(),
            killer_side: TeamNumber::CT,
            victim_steam_id: "2".to_string(),
            victim_name: "Bob".to_string(),
            victim_side: TeamNumber::T,
            victim_x: 0.0,
            victim_y: 0.0,
            victim_z: 0.0,
            weapon_name: "M4A1-S".to_string(),
            weapon_type: WeaponType::Rifle,
        }];

        let tl = build_timeline_view_model(
            &round,
            64.0,
            600,
            500.0,
            &kills,
            Some(&exploded),
            Some(&planted),
        );
        assert_eq!(tl.elapsed_width, 250.0);
        assert_eq!(tl.freezetime_end.tooltip, "00:01 Freeze time ended");
        assert_eq!(tl.kills[0].color, "#f29423");
        assert_eq!(
            tl.bomb_planted.unwrap().indicator.tooltip,
            "00:10 Bomb planted by p1 at site A"
        );
        assert_eq!(
            tl.bomb_exploded.unwrap().tooltip,
            "00:14 Bomb planted by p1 exploded at site A"
        );
    }

    #[test]
    fn controls_audio_legends_and_shortcuts() {
        assert_eq!(format_audio_time(125.9), "02:05");
        assert_eq!(waveform_colors(ThemeName::Dark), ("#CCCCCC", "#333333"));
        assert!(show_valve_no_voice_warning(DemoSource::Valve));
        assert!(matches!(
            classify_voice_export_error("a.dem", ErrorCode::BadCpuType),
            Some(VoiceExportFeedback::Error(_))
        ));
        assert!(matches!(
            classify_voice_export_error("a.dem", ErrorCode::CsVoiceExtractorNoVoiceDataFound),
            Some(VoiceExportFeedback::Warning(_))
        ));

        assert_eq!(build_bomb_damage_legend(BombDamageModel::Baked).len(), 5);
        assert_eq!(build_bomb_damage_legend(BombDamageModel::Legacy).len(), 6);

        assert_eq!(step_speed_right(3.8), SPEED_MAX);
        assert_eq!(step_speed_left(0.6), SPEED_MIN);
        assert!(should_toggle_fullscreen_key("f", false));
        assert!(!should_toggle_fullscreen_key("f", true));
        assert!(should_next_round_key("n", false, false));
        assert!(!should_previous_round_key("p", false, true));

        let bounds = lower_radar_bounds(1024.0);
        assert_eq!(bounds.y_min, -2048.0);
        assert_eq!(build_settings_switches(&Viewer2DSettings::default()).len(), 5);
        let bar = build_playback_bar_view_model(12, 1.5, true, 1, 24, ViewerMode::Drawing, true);
        assert!(bar.has_audio);
        assert_eq!(bar.speed_label, "1.5x");
        assert_eq!(bar.play_pause_icon, "pause");
        assert!(bar.previous_round_disabled);
        assert!(!bar.next_round_disabled);
        assert!(bar.drawing_active);
    }
}
