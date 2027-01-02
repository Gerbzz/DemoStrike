//! Pure-Rust file-by-file port of `src/common/types/**` (129 TypeScript modules).

pub mod analysis;
pub mod analysis_status;
pub mod analysis_status_filter;
pub mod archive_format;
pub mod argument;
pub mod audio_extensions;
pub mod ban_filter;
pub mod ban_stats;
pub mod banned_steam_account;
pub mod base_event;
pub mod bomb_defuse_start;
pub mod bomb_defused;
pub mod bomb_exploded;
pub mod bomb_plant_phase;
pub mod bomb_plant_start;
pub mod bomb_planted;
pub mod camera;
pub mod charts;
pub mod chat_message;
pub mod chicken_death;
pub mod chicken_position;
pub mod chicken_timeline;
pub mod clutch;
pub mod column_id;
pub mod counter_strike;
pub mod cs2_plugin_version;
pub mod custom_camera_focus;
pub mod daemon;
pub mod damage;
pub mod database_mode;
pub mod decoy_start;
pub mod demo;
pub mod display_mode;
pub mod download_status;
pub mod duel_matrix_row;
pub mod encoder_software;
pub mod external_types;
pub mod faceit_account;
pub mod faceit_match;
pub mod five_eplay_account;
pub mod five_eplay_match;
pub mod flashbang_explode;
pub mod flashbang_matrix_row;
pub mod grenade_bounce;
pub mod grenade_buy;
pub mod grenade_position;
pub mod grenade_projectile_destroy;
pub mod grenade_throw;
pub mod grenade_timeline;
pub mod he_grenade_explode;
pub mod heatmap_event;
pub mod heatmap_filters;
pub mod heatmap_time_range;
pub mod hostage_pick_up_start;
pub mod hostage_picked_up;
pub mod hostage_rescued;
pub mod hostage_timeline;
pub mod ignored_steam_account;
pub mod image_information;
pub mod inferno_timeline;
pub mod is_valid_game;
pub mod kill;
pub mod last_match;
pub mod load_demos_progress;
pub mod map;
pub mod map_bomb_damage;
pub mod map_stats;
pub mod match_model;
pub mod match_player;
pub mod match_table;
pub mod opening_duel_result;
pub mod perspective;
pub mod player;
pub mod player_blind;
pub mod player_camera_focus;
pub mod player_economy;
pub mod player_movement;
pub mod player_position;
pub mod player_profile;
pub mod player_sequence_event;
pub mod player_state;
pub mod player_table;
pub mod player_timeline;
pub mod player_watch_info;
pub mod point;
pub mod ranking_filter;
pub mod recording_output;
pub mod recording_system;
pub mod renown_account;
pub mod renown_match;
pub mod round;
pub mod search;
pub mod sequence;
pub mod sequence_player_options;
pub mod shot;
pub mod size;
pub mod smoke_start;
pub mod startup_behavior;
pub mod status;
pub mod tag;
pub mod team;
pub mod team_bombs_stats;
pub mod team_economy_stats;
pub mod team_match_side_stats;
pub mod team_profile;
pub mod team_table;
pub mod theme_name;
pub mod third_party_account;
pub mod timeline_position;
pub mod tri_state_filter;
pub mod valve_match;
pub mod video;
pub mod video_container;
pub mod video_filename_placeholders;
pub mod video_status;
pub mod watch_player_options;
pub mod watch_type;
pub mod xlsx;

pub use analysis::Analysis;
pub use analysis_status::AnalysisStatus;
pub use analysis_status_filter::AnalysisStatusFilter;
pub use archive_format::{
    is_single_stream_archive_format, ArchiveFormat, SingleStreamArchiveFormat,
    SUPPORTED_ARCHIVE_FORMATS,
};
pub use argument::Argument;
pub use audio_extensions::{is_supported_audio_extension, SUPPORTED_AUDIO_EXTENSIONS};
pub use ban_filter::BanFilter;
pub use ban_stats::BanStats;
pub use banned_steam_account::BannedSteamAccount;
pub use base_event::BaseEvent;
pub use bomb_defuse_start::BombDefuseStart;
pub use bomb_defused::BombDefused;
pub use bomb_exploded::BombExploded;
pub use bomb_plant_phase::BombPlantPhase;
pub use bomb_plant_start::BombPlantStart;
pub use bomb_planted::BombPlanted;
pub use camera::{Camera, CameraCoordinates};
pub use charts::{
    CompetitiveRankHistory, PlayerChartDataField, PlayerChartsData, PremierRankHistory,
};
pub use chat_message::ChatMessage;
pub use chicken_death::ChickenDeath;
pub use chicken_position::ChickenPosition;
pub use chicken_timeline::ChickenTimeline;
pub use clutch::Clutch;
pub use column_id::{ColumnID, ColumnId};
pub use counter_strike::{
    CompetitiveRank, Cs2RankType, CsgoRankType, DemoSource, DemoType, EconomyType, ExportFormat,
    Game, GameMode, GameType, GrenadeName, HitGroup, HostageState, InvalidIntEnumError,
    PlayerColor, PremierRank, Rank, RankType, RoundEndReason, TeamLetter, TeamNumber, WeaponName,
    WeaponType, SUPPORTED_DEMO_SOURCES,
};
pub use cs2_plugin_version::CS2PluginVersion;
pub use custom_camera_focus::CustomCameraFocus;
pub use daemon::Daemon;
pub use damage::Damage;
pub use database_mode::DatabaseMode;
pub use decoy_start::DecoyStart;
pub use demo::Demo;
pub use display_mode::DisplayMode;
pub use download_status::DownloadStatus;
pub use duel_matrix_row::DuelMatrixRow;
pub use encoder_software::{is_valid_encoder_software, EncoderSoftware};
pub use external_types::{
    ArgumentName, EconomyBan, ErrorCode, FfmpegSettings, PlayerOpeningDuelsStats,
    PlayerOpeningDuelsStatsPerSide, PlayerUtilityStats, RadarLevel,
};
pub use faceit_account::FaceitAccount;
pub use faceit_match::{FaceitMatch, FaceitPlayer, FaceitTeam};
pub use five_eplay_account::FiveEPlayAccount;
pub use five_eplay_match::{FiveEPlayMatch, FiveEPlayPlayer, FiveEPlayTeam};
pub use flashbang_explode::FlashbangExplode;
pub use flashbang_matrix_row::FlashbangMatrixRow;
pub use grenade_bounce::GrenadeBounce;
pub use grenade_buy::GrenadeBuy;
pub use grenade_position::GrenadePosition;
pub use grenade_projectile_destroy::GrenadeProjectileDestroy;
pub use grenade_throw::{Coordinates, GrenadeThrow};
pub use grenade_timeline::GrenadeTimeline;
pub use he_grenade_explode::HeGrenadeExplode;
pub use heatmap_event::HeatmapEvent;
pub use heatmap_filters::{MatchHeatmapFilter, PlayerHeatmapFilter, TeamHeatmapFilter};
pub use heatmap_time_range::HeatmapTimeRange;
pub use hostage_pick_up_start::HostagePickUpStart;
pub use hostage_picked_up::HostagePickedUp;
pub use hostage_rescued::HostageRescued;
pub use hostage_timeline::{HostageTimeline, HostageTimelineState};
pub use ignored_steam_account::IgnoredSteamAccount;
pub use image_information::ImageInformation;
pub use inferno_timeline::{InfernoConvexHull, InfernoTimeline};
pub use is_valid_game::{is_valid_game, is_valid_game_value};
pub use kill::Kill;
pub use last_match::LastMatch;
pub use load_demos_progress::{LoadDemosProgress, LoadDemosStep};
pub use map::Map;
pub use map_bomb_damage::{
    BombDamageLayerLevel, BombSiteLetter, MapBombDamage, MapBombDamageGrid, MapBombDamageLayer,
    MapBombDamageSite, Vector3,
};
pub use map_stats::{MapStats, PlayerMapsStats};
pub use match_model::Match;
pub use match_player::MatchPlayer;
pub use match_table::{MatchTable, MatchTablePlayer};
pub use opening_duel_result::OpeningDuelResult;
pub use perspective::{is_valid_perspective, Perspective};
pub use player::Player;
pub use player_blind::PlayerBlind;
pub use player_camera_focus::PlayerCameraFocus;
pub use player_economy::PlayerEconomy;
pub use player_movement::PlayerMovement;
pub use player_position::PlayerPosition;
pub use player_profile::PlayerProfile;
pub use player_sequence_event::{is_valid_player_sequence_event, PlayerSequenceEvent};
pub use player_state::PlayerState;
pub use player_table::PlayerTable;
pub use player_timeline::PlayerTimeline;
pub use player_watch_info::PlayerWatchInfo;
pub use point::Point;
pub use ranking_filter::RankingFilter;
pub use recording_output::{is_valid_recording_output, RecordingOutput};
pub use recording_system::{is_valid_recording_system, RecordingSystem};
pub use renown_account::RenownAccount;
pub use renown_match::{RenownMatch, RenownPlayer, RenownTeam};
pub use round::Round;
pub use search::{
    ClutchResult, KillResult, MapNamesFilter, MultiKillResult, NinjaDefuseResult, PlayerResult,
    PlayersFilter, RoundResult, SearchEvent, SearchFilter, SearchResult,
};
pub use sequence::Sequence;
pub use sequence_player_options::SequencePlayerOptions;
pub use shot::Shot;
pub use size::Size;
pub use smoke_start::SmokeStart;
pub use startup_behavior::StartupBehavior;
pub use status::Status;
pub use tag::Tag;
pub use team::Team;
pub use team_bombs_stats::TeamBombsStats;
pub use team_economy_stats::TeamEconomyStats;
pub use team_match_side_stats::TeamMatchSideStats;
pub use team_profile::TeamProfile;
pub use team_table::TeamTable;
pub use theme_name::ThemeName;
pub use third_party_account::ThirdPartyAccount;
pub use timeline_position::TimelinePosition;
pub use tri_state_filter::TriStateFilter;
pub use valve_match::{ValveMatch, ValveMatchResult, ValvePlayer, ValvePlayerRound};
pub use video::{AddVideoPayload, Video, WatchVideoSequencesPayload};
pub use video_container::{is_valid_video_container, VideoContainer};
pub use video_filename_placeholders::VideoFilenamePlaceholder;
pub use video_status::VideoStatus;
pub use watch_player_options::{OnGameStartCallback, WatchPlayerOptions};
pub use watch_type::WatchType;
pub use xlsx::{ExportToXlsxProgressPayload, ExportToXlsxSuccessPayload, XlsxOutputType};

/// Complete list of all 129 TypeScript source files from bucket `"common/types"` ported to Rust.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/common/types/5eplay-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/5eplay-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/analysis-status-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/analysis-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/analysis.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/archive-format.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/argument.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/audio-extensions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/ban-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/ban-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/banned-steam-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/base-event.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-defuse-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-defused.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-exploded.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-plant-phase.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-plant-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-planted.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/camera.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/charts/competitive-rank-history.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/charts/player-charts-data.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/charts/premier-rank-history.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/chat-message.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/chicken-death.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/chicken-position.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/chicken-timeline.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/clutch.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/column-id.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/counter-strike.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/cs2-plugin-version.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/custom-camera-focus.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/daemon.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/damage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/database-mode.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/decoy-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/demo.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/display-mode.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/download-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/duel-matrix-row.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/encoder-software.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/faceit-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/faceit-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/flashbang-explode.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/flashbang-matrix-row.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-bounce.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-buy.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-position.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-projectile-destroy.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-throw.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-timeline.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/he-grenade-explode.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/heatmap-event.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/heatmap-filters.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/heatmap-time-range.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/hostage-pick-up-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/hostage-picked-up.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/hostage-rescued.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/hostage-timeline.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/ignored-steam-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/image-information.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/inferno-timeline.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/is-valid-game.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/kill.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/last-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/load-demos-progress.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/map-bomb-damage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/map-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/map.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/match-player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/match-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/opening-duel-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/perspective.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-blind.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-camera-focus.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-economy.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-movement.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-position.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-profile.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-sequence-event.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-timeline.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player-watch-info.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/point.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/ranking-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/recording-output.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/recording-system.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/renown-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/renown-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/round.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/clutch-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/kill-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/map-names-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/multi-kill-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/ninja-defuse-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/player-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/players-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/round-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/search-event.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/search-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/search/search-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/sequence-player-options.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/sequence.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/shot.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/size.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/smoke-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/startup-behavior.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/tag.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/team-bombs-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/team-economy-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/team-match-side-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/team-profile.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/team-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/team.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/theme-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/third-party-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/timeline-position.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/tri-state-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/valve-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/video-container.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/video-filename-placeholders.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/video-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/video.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/watch-player-options.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/watch-type.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/types/xlsx.ts",
];

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashSet};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    use super::*;

    #[test]
    fn ported_source_files_manifest_is_complete_and_unique() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 129);
        let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 129);
        for path in PORTED_SOURCE_FILES {
            assert!(
                path.starts_with("rust-candidate/upstream/cs-demo-manager/src/common/types/")
                    && path.ends_with(".ts"),
                "unexpected manifest path: {path}"
            );
        }
    }

    #[test]
    fn numeric_enums_serialize_and_deserialize_as_integers() {
        assert_eq!(serde_json::to_string(&TeamNumber::CT).unwrap(), "3");
        assert_eq!(serde_json::from_str::<TeamNumber>("2").unwrap(), TeamNumber::T);
        assert!(serde_json::from_str::<TeamNumber>("99").is_err());

        assert_eq!(serde_json::to_string(&PlayerColor::Grey).unwrap(), "-1");
        assert_eq!(serde_json::from_str::<PlayerColor>("-1").unwrap(), PlayerColor::Grey);

        assert_eq!(serde_json::to_string(&HitGroup::Gear).unwrap(), "10");
        assert_eq!(serde_json::from_str::<HitGroup>("1").unwrap(), HitGroup::Head);
        assert!(serde_json::from_str::<HitGroup>("9").is_err());

        assert_eq!(serde_json::to_string(&RoundEndReason::BombDefused).unwrap(), "7");
        assert_eq!(
            serde_json::from_str::<RoundEndReason>("20").unwrap(),
            RoundEndReason::CounterTerroristsReachedHostage
        );

        assert_eq!(serde_json::to_string(&CompetitiveRank::GlobalElite).unwrap(), "18");
        assert_eq!(serde_json::to_string(&RankType::PremierMode).unwrap(), "11");
        assert_eq!(RankType::from(Cs2RankType::ClassicCompetitive), RankType::Cs2ClassicCompetitive);
        assert_eq!(RankType::from(CsgoRankType::ClassicCompetitive), RankType::CsgoClassicCompetitive);

        assert_eq!(serde_json::to_string(&ValveMatchResult::CTWon).unwrap(), "2");
        assert_eq!(serde_json::to_string(&ErrorCode::DemoNotFound).unwrap(), "404");
        assert_eq!(serde_json::from_str::<ErrorCode>("4102").unwrap(), ErrorCode::InvalidJson);
        assert!(ErrorCode::try_from(99999).is_err());

        assert_eq!(serde_json::to_string(&GameType::FFA).unwrap(), "6");
        assert_eq!(serde_json::to_string(&HostageState::Rescued).unwrap(), "6");
    }

    #[test]
    fn string_enums_and_validators_match_upstream_values() {
        assert_eq!(serde_json::to_string(&Game::CS2LT).unwrap(), "\"CS2 LT\"");
        assert_eq!(serde_json::to_string(&DemoSource::FiveEPlay).unwrap(), "\"5eplay\"");
        assert_eq!(SUPPORTED_DEMO_SOURCES.len(), 18);
        assert!(!SUPPORTED_DEMO_SOURCES.contains(&DemoSource::Unknown));
        assert!(!SUPPORTED_DEMO_SOURCES.contains(&DemoSource::Cevo));

        assert_eq!(serde_json::to_string(&WeaponName::AK47).unwrap(), "\"AK-47\"");
        assert_eq!(serde_json::to_string(&WeaponName::FiveSeven).unwrap(), "\"Five-SeveN\"");
        assert_eq!(serde_json::to_string(&WeaponName::Zeus).unwrap(), "\"Zeus x27\"");
        assert_eq!(WeaponName::from(GrenadeName::HE), WeaponName::HEGrenade);

        assert_eq!(serde_json::to_string(&CS2PluginVersion::V14196).unwrap(), "\"14196\"");
        assert_eq!(serde_json::to_string(&CS2PluginVersion::Latest).unwrap(), "\"latest\"");
        assert_eq!(
            serde_json::to_string(&VideoFilenamePlaceholder::Framerate).unwrap(),
            "\"{framerate}\""
        );
        assert_eq!(serde_json::to_string(&HeatmapEvent::HeGrenade).unwrap(), "\"heGrenade\"");
        assert_eq!(serde_json::to_string(&BanFilter::VacBanned).unwrap(), "\"vacBanned\"");
        assert_eq!(
            serde_json::to_string(&PlayerChartDataField::ClutchWonPercentage).unwrap(),
            "\"clutchWonPercentage\""
        );

        assert!(is_valid_game("CS2"));
        assert!(is_valid_game("CS2 LT"));
        assert!(!is_valid_game("CS1.6"));
        assert!(is_valid_game_value(&serde_json::json!("CSGO")));
        assert!(!is_valid_game_value(&serde_json::json!(123)));

        assert_eq!(SUPPORTED_ARCHIVE_FORMATS.len(), 4);
        assert!(!is_single_stream_archive_format("zip"));
        assert!(is_single_stream_archive_format("gz"));
        assert!(is_single_stream_archive_format("bz2"));
        assert!(is_single_stream_archive_format("zst"));
        assert!(!is_single_stream_archive_format("tar"));

        assert_eq!(SUPPORTED_AUDIO_EXTENSIONS.len(), 6);
        assert!(is_supported_audio_extension("flac"));
        assert!(is_supported_audio_extension(".MP3"));
        assert!(!is_supported_audio_extension("avi"));

        assert!(is_valid_encoder_software("FFmpeg"));
        assert!(is_valid_encoder_software("VirtualDub"));
        assert!(!is_valid_encoder_software("HandBrake"));

        assert!(is_valid_perspective("player"));
        assert!(is_valid_perspective("enemy"));
        assert!(!is_valid_perspective("spectator"));

        assert!(is_valid_player_sequence_event("kills"));
        assert!(is_valid_player_sequence_event("rounds"));
        assert!(!is_valid_player_sequence_event("assists"));

        assert!(is_valid_recording_output("images-and-video"));
        assert!(!is_valid_recording_output("audio"));

        assert!(is_valid_recording_system("CS"));
        assert!(is_valid_recording_system("HLAE"));
        assert!(!is_valid_recording_system("OBS"));

        assert!(is_valid_video_container("mp4"));
        assert!(is_valid_video_container("mkv"));
        assert!(!is_valid_video_container("webm"));
    }

    #[test]
    fn column_id_round_trips_both_integer_and_bigint_string() {
        let num_id = ColumnID::from(42_i64);
        let str_id = ColumnID::from("9007199254740993");

        let num_json = serde_json::to_string(&num_id).unwrap();
        let str_json = serde_json::to_string(&str_id).unwrap();

        assert_eq!(num_json, "42");
        assert_eq!(str_json, "\"9007199254740993\"");
        assert_eq!(serde_json::from_str::<ColumnID>(&num_json).unwrap(), num_id);
        assert_eq!(serde_json::from_str::<ColumnID>(&str_json).unwrap(), str_id);
    }

    fn sample_base_event(id: ColumnID) -> BaseEvent {
        BaseEvent {
            id,
            match_checksum: "abc123checksum".to_owned(),
            tick: 12800,
            round_number: 5,
        }
    }

    fn sample_kill() -> Kill {
        Kill {
            base: sample_base_event(ColumnID::from(101_i64)),
            killer_steam_id: "76561198000000001".to_owned(),
            killer_name: "Alice".to_owned(),
            killer_side: TeamNumber::CT,
            killer_team_name: "Team A".to_owned(),
            killer_x: 100.5,
            killer_y: -250.25,
            killer_z: 16.0,
            is_killer_airborne: false,
            is_killer_blinded: false,
            victim_steam_id: "76561198000000002".to_owned(),
            victim_name: "Bob".to_owned(),
            victim_side: TeamNumber::T,
            victim_team_name: "Team B".to_owned(),
            victim_x: 420.0,
            victim_y: 12.5,
            victim_z: 16.0,
            is_victim_airborne: false,
            is_victim_blinded: true,
            assister_steam_id: "".to_owned(),
            assister_name: "".to_owned(),
            assister_side: TeamNumber::UNASSIGNED,
            assister_team_name: "".to_owned(),
            assister_x: 0.0,
            assister_y: 0.0,
            assister_z: 0.0,
            is_headshot: true,
            penetrated_objects: 0,
            is_assisted_flash: false,
            is_killer_controlling_bot: false,
            is_victim_controlling_bot: false,
            is_assister_controlling_bot: false,
            is_trade_kill: false,
            is_trade_death: false,
            is_through_smoke: false,
            is_no_scope: false,
            distance: 398.4,
            time_to_kill: Some(215.5),
            weapon_name: WeaponName::AK47,
            weapon_type: WeaponType::Rifle,
        }
    }

    #[test]
    fn search_result_untagged_round_trips_all_five_variants() {
        let multi_kill = SearchResult::MultiKills(vec![MultiKillResult {
            id: "mk-1".to_owned(),
            match_checksum: "abc123checksum".to_owned(),
            match_tickrate: 64.0,
            demo_path: "/demos/match.dem".to_owned(),
            game: Game::CS2,
            tick: 12800,
            killer_steam_id: "76561198000000001".to_owned(),
            killer_name: "Alice".to_owned(),
            round_number: 5,
            map_name: "de_mirage".to_owned(),
            date: "2026-01-01T12:00:00Z".to_owned(),
            side: TeamNumber::CT,
            kills: vec![sample_kill()],
            round_comment: "clean 4k".to_owned(),
        }]);

        let clutch = SearchResult::Clutches(vec![ClutchResult {
            clutch: Clutch {
                base: sample_base_event(ColumnID::from("9007199254740999")),
                opponent_count: 3,
                side: TeamNumber::T,
                won: true,
                clutcher_steam_id: "76561198000000001".to_owned(),
                clutcher_name: "Alice".to_owned(),
                has_clutcher_survived: true,
                clutcher_kill_count: 3,
            },
            game: Game::CS2,
            map_name: "de_inferno".to_owned(),
            date: "2026-01-02T12:00:00Z".to_owned(),
            demo_path: "/demos/match2.dem".to_owned(),
            round_comment: "1v3".to_owned(),
        }]);

        let ninja = SearchResult::NinjaDefuses(vec![NinjaDefuseResult {
            bomb_defused: BombDefused {
                base: sample_base_event(ColumnID::from(202_i64)),
                site: "A".to_owned(),
                defuser_steam_id: "76561198000000001".to_owned(),
                defuser_name: "Alice".to_owned(),
                is_defuser_controlling_bot: false,
                x: 10.0,
                y: 20.0,
                z: 30.0,
                ct_alive_count: 1,
                t_alive_count: 3,
            },
            map_name: "de_nuke".to_owned(),
            date: "2026-01-03T12:00:00Z".to_owned(),
            demo_path: "/demos/match3.dem".to_owned(),
            game: Game::CS2,
            round_comment: "smoke defuse".to_owned(),
        }]);

        let round_res = SearchResult::Rounds(vec![RoundResult {
            round: Round {
                id: ColumnID::from(303_i64),
                match_checksum: "abc123checksum".to_owned(),
                number: 1,
                start_tick: 100,
                freezetime_end_tick: 1060,
                end_tick: 6400,
                end_officially_tick: 6720,
                team_a_score: 1,
                team_b_score: 0,
                team_a_side: TeamNumber::CT,
                team_b_side: TeamNumber::T,
                team_a_start_money: 4000,
                team_b_start_money: 4000,
                team_a_money_spent: 3650,
                team_b_money_spent: 3800,
                team_a_equipment_value: 4150,
                team_b_equipment_value: 4200,
                team_a_economy_type: EconomyType::Pistol,
                team_b_economy_type: EconomyType::Pistol,
                duration: 83.4,
                end_reason: RoundEndReason::CtWin,
                winner_team_name: "Team A".to_owned(),
                winner_side: TeamNumber::CT,
                tag_ids: vec!["tag-1".to_owned()],
                comment: "pistol".to_owned(),
            },
            map_name: "de_ancient".to_owned(),
            date: "2026-01-04T12:00:00Z".to_owned(),
            demo_path: "/demos/match4.dem".to_owned(),
            game: Game::CS2,
        }]);

        let kill_res = SearchResult::Kills(vec![KillResult {
            id: "k-1".to_owned(),
            side: TeamNumber::CT,
            tick: 12800,
            killer_steam_id: "76561198000000001".to_owned(),
            killer_name: "Alice".to_owned(),
            round_number: 5,
            map_name: "de_mirage".to_owned(),
            date: "2026-01-01T12:00:00Z".to_owned(),
            demo_path: "/demos/match.dem".to_owned(),
            game: Game::CS2,
            match_checksum: "abc123checksum".to_owned(),
            kills: vec![sample_kill()],
            round_comment: "entry".to_owned(),
        }]);

        for variant in [multi_kill, clutch, ninja, round_res, kill_res] {
            let json = serde_json::to_string(&variant).unwrap();
            let decoded: SearchResult = serde_json::from_str(&json).unwrap();
            assert_eq!(decoded, variant);
        }
    }

    #[test]
    fn player_profile_and_position_deduplicate_intersection_keys() {
        let position = PlayerPosition {
            tick: 6400,
            player_steam_id: "76561198000000001".to_owned(),
            player_name: "Alice".to_owned(),
            x: 12.5,
            y: -44.0,
            z: 64.0,
            yaw: 90.0,
            flash_duration_remaining: 0.0,
            is_ducking: true,
            is_airborne: false,
            is_alive: true,
            side: TeamNumber::CT,
            money: 4750,
            health: 100,
            armor: 100,
            has_helmet: true,
            has_bomb: false,
            has_defuse_kit: true,
            is_scoping: false,
            is_defusing: false,
            is_planting: false,
            is_grabbing_hostage: false,
            active_weapon_name: WeaponName::M4A4,
            equipments: "Kevlar + Helmet,Defuse Kit".to_owned(),
            grenades: "Smoke Grenade,Flashbang".to_owned(),
            pistols: "USP-S".to_owned(),
            smgs: "".to_owned(),
            rifles: "M4A4".to_owned(),
            heavy: "".to_owned(),
        };
        let pos_json = serde_json::to_string(&position).unwrap();
        let pos_back: PlayerPosition = serde_json::from_str(&pos_json).unwrap();
        assert_eq!(pos_back, position);
        assert_eq!(position.to_movement().tick, 6400);
        assert_eq!(position.to_state().active_weapon_name, WeaponName::M4A4);

        let mut enemy_ranks = BTreeMap::new();
        enemy_ranks.insert(18_i32, 4_u32);
        enemy_ranks.insert(15420_i32, 2_u32);

        let profile = PlayerProfile {
            player: Player {
                steam_id: "76561198000000001".to_owned(),
                name: "Alice".to_owned(),
                avatar: Some("https://example.com/a.jpg".to_owned()),
                match_count: 10,
                premier_rank: 19500,
                competitive_rank: CompetitiveRank::GlobalElite,
                comment: "IGL".to_owned(),
                lost_match_count: 3,
                tied_match_count: 1,
                won_match_count: 6,
                round_count: 240,
                round_count_as_ct: 120,
                round_count_as_t: 120,
                kill_count: 210,
                death_count: 150,
                assist_count: 45,
                damage_health: 22400,
                damage_armor: 3100,
                average_damage_per_round: 93.3,
                average_kills_per_round: 0.88,
                average_deaths_per_round: 0.63,
                average_utility_damage_per_round: 8.5,
                headshot_count: 112,
                headshot_percentage: 53.3,
                mvp_count: 32,
                first_kill_count: 28,
                first_death_count: 19,
                bomb_planted_count: 14,
                bomb_defused_count: 9,
                kill_death_ratio: 1.4,
                kast: 76.2,
                utility_damage: 2040,
                trade_kill_count: 24,
                trade_death_count: 18,
                first_trade_kill_count: 7,
                first_trade_death_count: 5,
                one_kill_count: 70,
                two_kill_count: 35,
                three_kill_count: 12,
                four_kill_count: 4,
                five_kill_count: 1,
                collateral_kill_count: 2,
                wallbang_kill_count: 6,
                hostage_rescued_count: 0,
                hltv_rating: 1.24,
                hltv_rating2: 1.29,
                wins_count: 6,
                last_ban_date: None,
                vac_ban_count: 0,
                game_ban_count: 0,
                is_community_banned: false,
                economy_ban: EconomyBan::None,
                has_private_profile: false,
                inspect_weapon_count: 42,
                average_time_to_damage: Some(240.5),
                average_time_to_kill: Some(310.2),
                death_while_inspecting_weapon_count: 1,
                opening_duels_stats: PlayerOpeningDuelsStats {
                    success_percentage: 59.6,
                    trade_percentage: 31.2,
                    best_weapon: WeaponName::AK47,
                },
                average_blind_time: 2.4,
                average_enemies_flashed: 1.3,
                average_he_grenade_damage: 18.7,
                average_smokes_thrown_per_match: 11.2,
            },
            clutches: vec![],
            enemy_count_per_rank: enemy_ranks,
            competitive_rank_history: vec![CompetitiveRankHistory {
                match_date: "2026-01-01".to_owned(),
                old_rank: CompetitiveRank::SupremeMasterFirstClass,
                rank: CompetitiveRank::GlobalElite,
                win_count: 100,
            }],
            premier_rank_history: vec![PremierRankHistory {
                match_date: "2026-01-02".to_owned(),
                rank: 19500,
                win_count: 50,
            }],
            maps_stats: vec![],
            last_matches: vec![],
            matches: vec![],
            charts_data: vec![],
            tag_ids: vec!["tag-a".to_owned()],
        };

        assert_eq!(profile.player.utility_stats().average_blind_time, 2.4);
        let json = serde_json::to_string(&profile).unwrap();
        let val: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(val["steamId"], "76561198000000001");
        assert_eq!(val["hltvRating2"], 1.29);
        assert_eq!(val["enemyCountPerRank"]["18"], 4);
        assert_eq!(val["enemyCountPerRank"]["15420"], 2);
        let decoded: PlayerProfile = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, profile);
    }

    #[test]
    fn exact_json_field_casing_and_callbacks_work() {
        let valve = ValveMatch {
            id: "match-1".to_owned(),
            demo_checksum: None,
            name: "match730_001".to_owned(),
            game: Game::CS2,
            map_name: "de_dust2".to_owned(),
            date: "2026-01-01T00:00:00Z".to_owned(),
            duration_in_seconds: 2400.0,
            score_team_started_ct: 13,
            score_team_started_t: 9,
            result: ValveMatchResult::CTWon,
            team_name_started_ct: "CT Team".to_owned(),
            team_name_started_t: "T Team".to_owned(),
            kill_count: 140,
            assist_count: 35,
            death_count: 140,
            players: vec![],
            demo_url: "https://example.com/match.dem.bz2".to_owned(),
            sharecode: "CSGO-abcde-fghij-klmno-pqrst-uvwxy".to_owned(),
            download_status: DownloadStatus::Downloaded,
            protobuf_bytes: vec![1, 2, 3, 255],
        };
        let v_val = serde_json::to_value(&valve).unwrap();
        assert_eq!(v_val["scoreTeamStartedCT"], 13);
        assert_eq!(v_val["scoreTeamStartedT"], 9);
        assert_eq!(v_val["teamNameStartedCT"], "CT Team");
        assert_eq!(v_val["sharecode"], "CSGO-abcde-fghij-klmno-pqrst-uvwxy");
        assert!(v_val.get("demoChecksum").is_none());
        assert_eq!(serde_json::from_value::<ValveMatch>(v_val).unwrap(), valve);

        let seq = Sequence {
            number: 1,
            start_tick: 1000,
            end_tick: 2000,
            show_x_ray: true,
            show_assists: true,
            show_only_death_notices: false,
            players_options: vec![],
            player_cameras: vec![],
            cameras: vec![],
            player_voices_enabled: false,
            record_audio: true,
            death_notices_duration: 5.0,
            cfg: None,
        };
        let seq_val = serde_json::to_value(&seq).unwrap();
        assert_eq!(seq_val["showXRay"], true);
        assert!(seq_val.get("cfg").is_none());
        assert_eq!(serde_json::from_value::<Sequence>(seq_val).unwrap(), seq);

        let video = Video {
            id: "vid-1".to_owned(),
            date: "2026-01-01".to_owned(),
            checksum: "abc".to_owned(),
            demo_path: "/demos/a.dem".to_owned(),
            map_name: "de_mirage".to_owned(),
            game: Game::CS2,
            tickrate: 64.0,
            recording_system: RecordingSystem::HLAE,
            recording_output: RecordingOutput::Video,
            encoder_software: EncoderSoftware::FFmpeg,
            framerate: 60,
            width: 1920,
            height: 1080,
            close_game_after_recording: true,
            keep_raw_files_on_game_error: false,
            concatenate_sequences: true,
            output_file_name: "{map}_{checksum}".to_owned(),
            ffmpeg_settings: FfmpegSettings {
                audio_bitrate: 320,
                constant_rate_factor: 18,
                custom_location_enabled: false,
                custom_executable_location: "".to_owned(),
                video_container: VideoContainer::MP4,
                video_codec: "libx264".to_owned(),
                audio_codec: "aac".to_owned(),
                input_parameters: "".to_owned(),
                output_parameters: "".to_owned(),
            },
            output_folder_path: "/videos".to_owned(),
            sequences: vec![seq],
            output: "".to_owned(),
            status: VideoStatus::Pending,
            true_view: true,
            error_code: Some(ErrorCode::FfmpegError),
            current_sequence: Some(1),
            current_sequence_position: Some(0),
        };
        let vid_json = serde_json::to_string(&video).unwrap();
        assert_eq!(serde_json::from_str::<Video>(&vid_json).unwrap(), video);

        let started = Arc::new(AtomicBool::new(false));
        let started_clone = Arc::clone(&started);
        let watch_opts = WatchPlayerOptions {
            demo_path: "/demos/a.dem".to_owned(),
            steam_id: "76561198000000001".to_owned(),
            perspective: Perspective::Player,
            on_game_start: Some(Arc::new(move || {
                started_clone.store(true, Ordering::SeqCst);
            })),
        };
        watch_opts.trigger_on_game_start();
        assert!(started.load(Ordering::SeqCst));
        let opts_json = serde_json::to_string(&watch_opts).unwrap();
        let opts_back: WatchPlayerOptions = serde_json::from_str(&opts_json).unwrap();
        assert_eq!(opts_back, watch_opts);
        assert!(opts_back.on_game_start.is_none());
    }

    #[test]
    fn composite_domain_models_round_trip_cleanly() {
        let demo = Demo {
            checksum: "chk123".to_owned(),
            game: Game::CS2,
            file_path: "/demos/test.dem".to_owned(),
            name: "test.dem".to_owned(),
            source: DemoSource::FaceIt,
            demo_type: DemoType::GOTV,
            date: "2026-01-01T00:00:00Z".to_owned(),
            network_protocol: 14196,
            build_number: 10000,
            server_name: "FACEIT".to_owned(),
            client_name: "GOTV Demo".to_owned(),
            tick_count: 150_000,
            tickrate: 64.0,
            frame_rate: 64.0,
            duration: 2343.75,
            map_name: "de_mirage".to_owned(),
            comment: "".to_owned(),
            share_code: "".to_owned(),
            tag_ids: vec![],
            valve_match: None,
            analyze_date: None,
        };
        let demo_val = serde_json::to_value(&demo).unwrap();
        assert_eq!(demo_val["type"], "GOTV");
        assert!(demo_val.get("valveMatch").is_none());
        assert_eq!(demo_val["analyzeDate"], serde_json::Value::Null);
        assert_eq!(serde_json::from_value::<Demo>(demo_val).unwrap(), demo);

        let bomb_dmg = MapBombDamage {
            version: 1,
            source_sha256: "deadbeef".to_owned(),
            min_network_protocol: 14152,
            grid: MapBombDamageGrid {
                origin_x: -3230.0,
                origin_y: 1713.0,
                cell_size: 32.0,
                columns: 128,
                rows: 128,
            },
            sites: vec![MapBombDamageSite {
                letter: BombSiteLetter::A,
                min: Vector3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                max: Vector3 {
                    x: 100.0,
                    y: 100.0,
                    z: 50.0,
                },
                lethal_reach: 520.0,
            }],
            layers: vec![MapBombDamageLayer {
                level: BombDamageLayerLevel::Upper,
                floor_z: "AAAA".to_owned(),
                distances: vec!["BBBB".to_owned()],
            }],
        };
        let bd_json = serde_json::to_string(&bomb_dmg).unwrap();
        assert_eq!(serde_json::from_str::<MapBombDamage>(&bd_json).unwrap(), bomb_dmg);

        let heatmap_filter = MatchHeatmapFilter {
            checksum: "chk123".to_owned(),
            event: HeatmapEvent::Kills,
            rounds: vec![1, 2, 3],
            sides: vec![TeamNumber::CT, TeamNumber::T],
            steam_ids: vec!["76561198000000001".to_owned()],
            team_names: vec!["Team A".to_owned()],
            radar_level: RadarLevel::Upper,
            threshold_z: Some(-495.0),
            time_range: HeatmapTimeRange {
                start_seconds: 0.0,
                end_seconds: None,
            },
            plant_phase: Some(BombPlantPhase::PostPlant),
        };
        let hf_json = serde_json::to_string(&heatmap_filter).unwrap();
        assert_eq!(
            serde_json::from_str::<MatchHeatmapFilter>(&hf_json).unwrap(),
            heatmap_filter
        );

        let five_e_acct = FiveEPlayAccount {
            account: ThirdPartyAccount {
                id: "u1".to_owned(),
                nickname: "Player1".to_owned(),
                avatar_url: "https://example.com/p1.png".to_owned(),
                is_current: true,
            },
            domain_id: "dom123".to_owned(),
        };
        let fe_val = serde_json::to_value(&five_e_acct).unwrap();
        assert_eq!(fe_val["id"], "u1");
        assert_eq!(fe_val["domainId"], "dom123");
        assert_eq!(
            serde_json::from_value::<FiveEPlayAccount>(fe_val).unwrap(),
            five_e_acct
        );

        let xlsx = ExportToXlsxSuccessPayload {
            output_type: XlsxOutputType::Folder,
            output_path: "/tmp/exports".to_owned(),
        };
        let xlsx_json = serde_json::to_string(&xlsx).unwrap();
        assert_eq!(
            serde_json::from_str::<ExportToXlsxSuccessPayload>(&xlsx_json).unwrap(),
            xlsx
        );
    }
}
