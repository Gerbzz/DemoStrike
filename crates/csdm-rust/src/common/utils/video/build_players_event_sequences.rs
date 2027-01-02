// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-event-sequences.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-event-sequences.test.ts

use super::build_players_options::{BuildPlayersOptionsInput, build_players_options};
use super::super::array::last_array_item_mut;
use super::super::counter_strike::WeaponName;
use super::types::{
    Perspective, PlayerCameraFocus, Sequence, SequenceKill, SequenceMatch, VideoSequenceSettings,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerEventType {
    Kills,
    Deaths,
}

pub struct BuildPlayersEventSequencesOptions<'a> {
    pub event: PlayerEventType,
    pub match_data: &'a SequenceMatch,
    pub steam_ids: &'a [String],
    pub rounds: &'a [u32],
    pub perspective: Perspective,
    pub weapons: &'a [WeaponName],
    pub settings: VideoSequenceSettings,
    pub start_seconds_before_event: f64,
    pub end_seconds_after_event: f64,
    pub first_sequence_number: u32,
    /// Steam IDs of players whose voices must be heard; falls back to `settings.player_voices_enabled` when `None`.
    pub voice_steam_ids: Option<&'a [String]>,
}

fn kill_subject_steam_id(kill: &SequenceKill, event: PlayerEventType) -> &str {
    match event {
        PlayerEventType::Kills => &kill.killer_steam_id,
        PlayerEventType::Deaths => &kill.victim_steam_id,
    }
}

fn get_steam_id_to_focus(
    kill: &SequenceKill,
    event: PlayerEventType,
    perspective: Perspective,
) -> String {
    let mut camera_focus_steam_id = kill_subject_steam_id(kill, event);
    if event == PlayerEventType::Kills
        && perspective == Perspective::Enemy
        && !kill.victim_steam_id.is_empty()
    {
        camera_focus_steam_id = &kill.victim_steam_id;
    } else if event == PlayerEventType::Deaths
        && perspective == Perspective::Enemy
        && !kill.killer_steam_id.is_empty()
    {
        camera_focus_steam_id = &kill.killer_steam_id;
    }

    camera_focus_steam_id.to_string()
}

pub fn build_players_event_sequences(
    options: BuildPlayersEventSequencesOptions<'_>,
) -> Vec<Sequence> {
    let BuildPlayersEventSequencesOptions {
        event,
        match_data,
        steam_ids,
        rounds,
        perspective,
        weapons,
        settings,
        start_seconds_before_event,
        end_seconds_after_event,
        first_sequence_number,
        voice_steam_ids,
    } = options;

    let mut player_events: Vec<&SequenceKill> = match_data
        .kills
        .iter()
        .filter(|kill| {
            if !rounds.is_empty() && !rounds.contains(&kill.round_number) {
                return false;
            }
            let subject = kill_subject_steam_id(kill, event);
            steam_ids.iter().any(|id| id == subject)
        })
        .collect();

    if !weapons.is_empty() {
        player_events.retain(|kill| weapons.contains(&kill.weapon_name));
    }

    if player_events.is_empty() {
        return Vec::new();
    }

    const MINIMUM_SECONDS_BETWEEN_TWO_EVENTS: f64 = 2.0;
    const MAX_SECONDS_BETWEEN_EVENTS: f64 = 10.0;

    let players_options = build_players_options(BuildPlayersOptionsInput {
        players: &match_data.players,
        highlighted_steam_ids: steam_ids,
        voice_steam_ids,
        player_voices_enabled: settings.player_voices_enabled,
    });
    let player_voices_enabled = players_options.iter().any(|opt| opt.is_voice_enabled);
    let mut sequences: Vec<Sequence> = Vec::new();

    let ticks_required_between_two_sequences =
        (match_data.tickrate * MINIMUM_SECONDS_BETWEEN_TWO_EVENTS).round() as i64;
    let additional_ticks_before_event =
        (match_data.tickrate * start_seconds_before_event).round() as i64;
    let additional_ticks_after_event =
        (match_data.tickrate * end_seconds_after_event).round() as i64;
    let max_ticks_between_events =
        (match_data.tickrate * MAX_SECONDS_BETWEEN_EVENTS).round() as i64;

    for (index, kill) in player_events.iter().enumerate() {
        let steam_id_to_focus = get_steam_id_to_focus(kill, event, perspective);
        let sequence_start_tick = 1_i64.max(kill.tick - additional_ticks_before_event);
        let mut sequence_end_tick =
            match_data.tick_count.min(kill.tick + additional_ticks_after_event);

        if let Some(next_kill) = player_events.get(index + 1) {
            let is_next_kill_too_close = kill.tick + max_ticks_between_events >= next_kill.tick;
            if is_next_kill_too_close {
                sequence_end_tick = match_data
                    .tick_count
                    .min(next_kill.tick + additional_ticks_after_event);
            }
        }

        if let Ok(previous_sequence) = last_array_item_mut(&mut sequences) {
            let are_sequences_overlapping = previous_sequence.end_tick
                + ticks_required_between_two_sequences
                >= sequence_start_tick;
            if are_sequences_overlapping {
                previous_sequence.end_tick = sequence_end_tick;
                let camera_focus_steam_id = get_steam_id_to_focus(kill, event, perspective);
                let previous_kill = player_events[index - 1];
                let midpoint_tick =
                    (((previous_kill.tick + kill.tick) as f64) / 2.0).round() as i64;
                let player_name = match_data
                    .players
                    .iter()
                    .find(|p| p.steam_id == camera_focus_steam_id)
                    .map(|p| p.name.clone())
                    .unwrap_or_default();
                previous_sequence.player_cameras.push(PlayerCameraFocus {
                    tick: midpoint_tick,
                    player_steam_id: camera_focus_steam_id,
                    player_name,
                });
                continue;
            }
        }

        let player_name = match_data
            .players
            .iter()
            .find(|p| p.steam_id == steam_id_to_focus)
            .map(|p| p.name.clone())
            .unwrap_or_default();

        sequences.push(Sequence {
            number: first_sequence_number + sequences.len() as u32,
            start_tick: sequence_start_tick,
            end_tick: sequence_end_tick,
            show_only_death_notices: settings.show_only_death_notices,
            death_notices_duration: settings.death_notices_duration,
            show_x_ray: settings.show_x_ray,
            show_assists: settings.show_assists,
            record_audio: settings.record_audio,
            player_voices_enabled,
            players_options: players_options.clone(),
            player_cameras: vec![PlayerCameraFocus {
                tick: sequence_start_tick,
                player_steam_id: steam_id_to_focus,
                player_name,
            }],
            cameras: Vec::new(),
            cfg: None,
        });
    }

    sequences
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::SequenceMatchPlayer;

    const KILLER_STEAM_ID: &str = "killer-steamId";

    fn killer_player() -> SequenceMatchPlayer {
        SequenceMatchPlayer {
            steam_id: KILLER_STEAM_ID.into(),
            name: "Killer name".into(),
        }
    }

    fn make_kill(tick: i64) -> SequenceKill {
        SequenceKill {
            tick,
            round_number: 1,
            killer_steam_id: KILLER_STEAM_ID.into(),
            victim_steam_id: "victim-steamId".into(),
            weapon_name: WeaponName::AK47,
        }
    }

    fn make_match(
        tick_count: i64,
        players: Vec<SequenceMatchPlayer>,
        kills: Vec<SequenceKill>,
    ) -> SequenceMatch {
        SequenceMatch {
            demo_file_path: "/demo/path".into(),
            tickrate: 10.0,
            tick_count,
            players,
            kills,
            rounds: vec![],
        }
    }

    #[test]
    fn generates_one_sequence_for_single_kill() {
        let match_data = make_match(100_000, vec![killer_player()], vec![make_kill(100)]);
        let sequences = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &match_data,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings::default(),
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: None,
        });

        assert_eq!(sequences.len(), 1);
        assert_eq!(sequences[0].number, 1);
        assert_eq!(sequences[0].start_tick, 50);
        assert_eq!(sequences[0].end_tick, 120);
    }

    #[test]
    fn merges_close_kills_into_single_sequence() {
        let match_data = make_match(
            100_000,
            vec![killer_player()],
            vec![
                make_kill(100),
                make_kill(3000),
                make_kill(3100),
                make_kill(3200),
                make_kill(6000),
            ],
        );

        let sequences = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &match_data,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings::default(),
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: None,
        });

        assert_eq!(sequences.len(), 3);
        assert_eq!((sequences[0].number, sequences[0].start_tick, sequences[0].end_tick), (1, 50, 120));
        assert_eq!((sequences[1].number, sequences[1].start_tick, sequences[1].end_tick), (2, 2950, 3220));
        assert_eq!((sequences[2].number, sequences[2].start_tick, sequences[2].end_tick), (3, 5950, 6020));
    }

    #[test]
    fn merges_same_tick_and_non_overlapping_and_clamps_bounds() {
        // Same tick kills
        let same_tick = make_match(
            100_000,
            vec![killer_player()],
            vec![make_kill(100), make_kill(100)],
        );
        let seqs = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &same_tick,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings::default(),
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: None,
        });
        assert_eq!(seqs.len(), 1);
        assert_eq!((seqs[0].start_tick, seqs[0].end_tick), (50, 120));

        // Adjacent without overlap (100 and 200)
        let adjacent = make_match(
            100_000,
            vec![killer_player()],
            vec![make_kill(100), make_kill(200)],
        );
        let seqs = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &adjacent,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings::default(),
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: None,
        });
        assert_eq!(seqs.len(), 1);
        assert_eq!((seqs[0].start_tick, seqs[0].end_tick), (50, 220));

        // Clamp start tick >= 1
        let early = make_match(100_000, vec![killer_player()], vec![make_kill(20)]);
        let seqs = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &early,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings::default(),
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: None,
        });
        assert_eq!(seqs[0].start_tick, 1);

        // Clamp end tick <= tick_count
        let late = make_match(100, vec![killer_player()], vec![make_kill(95)]);
        let seqs = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &late,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings::default(),
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: None,
        });
        assert_eq!(seqs[0].end_tick, 100);
    }

    #[test]
    fn configures_player_voices_options() {
        let teammate_id = "teammate-steamId";
        let match_data = make_match(
            100_000,
            vec![
                killer_player(),
                SequenceMatchPlayer {
                    steam_id: teammate_id.into(),
                    name: "Teammate name".into(),
                },
            ],
            vec![make_kill(100)],
        );

        let all_on = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &match_data,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings {
                player_voices_enabled: true,
                ..Default::default()
            },
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: None,
        });
        assert!(all_on[0].player_voices_enabled);
        assert_eq!(
            all_on[0]
                .players_options
                .iter()
                .map(|o| o.is_voice_enabled)
                .collect::<Vec<_>>(),
            vec![true, true]
        );

        let all_off = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &match_data,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings {
                player_voices_enabled: false,
                ..Default::default()
            },
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: None,
        });
        assert!(!all_off[0].player_voices_enabled);
        assert_eq!(
            all_off[0]
                .players_options
                .iter()
                .map(|o| o.is_voice_enabled)
                .collect::<Vec<_>>(),
            vec![false, false]
        );

        let voice_ids = [teammate_id.to_string()];
        let selected = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &match_data,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings {
                player_voices_enabled: false,
                ..Default::default()
            },
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: Some(&voice_ids),
        });
        assert!(selected[0].player_voices_enabled);
        assert!(!selected[0].players_options[0].is_voice_enabled);
        assert!(selected[0].players_options[1].is_voice_enabled);

        let empty_voice_ids: [String; 0] = [];
        let empty = build_players_event_sequences(BuildPlayersEventSequencesOptions {
            event: PlayerEventType::Kills,
            match_data: &match_data,
            steam_ids: &[KILLER_STEAM_ID.into()],
            rounds: &[],
            perspective: Perspective::Player,
            weapons: &[],
            settings: VideoSequenceSettings {
                player_voices_enabled: true,
                ..Default::default()
            },
            start_seconds_before_event: 5.0,
            end_seconds_after_event: 2.0,
            first_sequence_number: 1,
            voice_steam_ids: Some(&empty_voice_ids),
        });
        assert!(!empty[0].player_voices_enabled);
        assert_eq!(
            empty[0]
                .players_options
                .iter()
                .map(|o| o.is_voice_enabled)
                .collect::<Vec<_>>(),
            vec![false, false]
        );
    }
}
