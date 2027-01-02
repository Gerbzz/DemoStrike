// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-rounds-sequences.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-rounds-sequences.test.ts

use super::build_players_options::{BuildPlayersOptionsInput, build_players_options};
use super::types::{PlayerCameraFocus, Sequence, SequenceMatch, VideoSequenceSettings};

pub struct BuildPlayersRoundsSequencesOptions<'a> {
    pub match_data: &'a SequenceMatch,
    pub steam_ids: &'a [String],
    pub rounds: &'a [u32],
    pub start_seconds_before_event: f64,
    pub end_seconds_after_event: f64,
    pub settings: VideoSequenceSettings,
    pub first_sequence_number: u32,
    /// Steam IDs of players whose voices must be heard; falls back to `settings.player_voices_enabled` when `None`.
    pub voice_steam_ids: Option<&'a [String]>,
}

pub fn build_players_rounds_sequences(
    options: BuildPlayersRoundsSequencesOptions<'_>,
) -> Vec<Sequence> {
    let BuildPlayersRoundsSequencesOptions {
        match_data,
        steam_ids,
        rounds,
        start_seconds_before_event,
        end_seconds_after_event,
        settings,
        first_sequence_number,
        voice_steam_ids,
    } = options;

    let mut sequences: Vec<Sequence> = Vec::new();
    let players_options = build_players_options(BuildPlayersOptionsInput {
        players: &match_data.players,
        highlighted_steam_ids: steam_ids,
        voice_steam_ids,
        player_voices_enabled: settings.player_voices_enabled,
    });
    let player_voices_enabled = players_options.iter().any(|opt| opt.is_voice_enabled);
    let before_ticks = (match_data.tickrate * start_seconds_before_event).round() as i64;
    let after_ticks = (match_data.tickrate * end_seconds_after_event).round() as i64;

    for steam_id in steam_ids {
        for round in &match_data.rounds {
            if !rounds.is_empty() && !rounds.contains(&round.number) {
                continue;
            }
            let player_death = match_data
                .kills
                .iter()
                .find(|kill| kill.round_number == round.number && &kill.victim_steam_id == steam_id);
            let end_tick = player_death.map(|k| k.tick).unwrap_or(round.end_tick);
            let start_tick = round.freezetime_end_tick - before_ticks;
            let player_name = match_data
                .players
                .iter()
                .find(|p| &p.steam_id == steam_id)
                .map(|p| p.name.clone())
                .unwrap_or_default();

            sequences.push(Sequence {
                number: first_sequence_number + sequences.len() as u32,
                start_tick,
                end_tick: end_tick + after_ticks,
                show_only_death_notices: settings.show_only_death_notices,
                death_notices_duration: settings.death_notices_duration,
                show_x_ray: settings.show_x_ray,
                show_assists: settings.show_assists,
                record_audio: settings.record_audio,
                player_voices_enabled,
                players_options: players_options.clone(),
                player_cameras: vec![PlayerCameraFocus {
                    tick: start_tick,
                    player_steam_id: steam_id.clone(),
                    player_name,
                }],
                cameras: Vec::new(),
                cfg: None,
            });
        }
    }

    sequences
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::counter_strike::WeaponName;
    use super::super::types::{SequenceKill, SequenceMatchPlayer, SequenceRound};

    fn fixture_match() -> SequenceMatch {
        SequenceMatch {
            demo_file_path: "/demo/path".into(),
            tickrate: 10.0,
            tick_count: 100_000,
            players: vec![
                SequenceMatchPlayer {
                    steam_id: "player-steamId".into(),
                    name: "Player name".into(),
                },
                SequenceMatchPlayer {
                    steam_id: "teammate-steamId".into(),
                    name: "Teammate name".into(),
                },
            ],
            rounds: vec![
                SequenceRound {
                    number: 1,
                    freezetime_end_tick: 100,
                    end_tick: 1000,
                },
                SequenceRound {
                    number: 2,
                    freezetime_end_tick: 1200,
                    end_tick: 2000,
                },
            ],
            kills: vec![SequenceKill {
                round_number: 2,
                victim_steam_id: "player-steamId".into(),
                killer_steam_id: "teammate-steamId".into(),
                tick: 1500,
                weapon_name: WeaponName::AK47,
            }],
        }
    }

    #[test]
    fn generates_round_sequences_and_respects_filters_and_voices() {
        let match_data = fixture_match();
        let steam_ids = ["player-steamId".to_string()];

        let seqs = build_players_rounds_sequences(BuildPlayersRoundsSequencesOptions {
            match_data: &match_data,
            steam_ids: &steam_ids,
            rounds: &[],
            start_seconds_before_event: 2.0,
            end_seconds_after_event: 3.0,
            settings: VideoSequenceSettings::default(),
            first_sequence_number: 1,
            voice_steam_ids: None,
        });
        assert_eq!(seqs.len(), 2);
        assert_eq!((seqs[0].number, seqs[0].start_tick, seqs[0].end_tick), (1, 80, 1030));
        assert_eq!(
            seqs[0].player_cameras,
            vec![PlayerCameraFocus {
                tick: 80,
                player_steam_id: "player-steamId".into(),
                player_name: "Player name".into(),
            }]
        );
        assert_eq!((seqs[1].number, seqs[1].start_tick, seqs[1].end_tick), (2, 1180, 1530));
        assert!(seqs[0].players_options[0].highlight_kill);
        assert!(!seqs[0].players_options[1].highlight_kill);

        // Selected rounds only
        let round2 = build_players_rounds_sequences(BuildPlayersRoundsSequencesOptions {
            match_data: &match_data,
            steam_ids: &steam_ids,
            rounds: &[2],
            start_seconds_before_event: 2.0,
            end_seconds_after_event: 3.0,
            settings: VideoSequenceSettings::default(),
            first_sequence_number: 1,
            voice_steam_ids: None,
        });
        assert_eq!(round2.len(), 1);
        assert_eq!(round2[0].start_tick, 1180);

        // Voice overrides
        let voice_ids = ["teammate-steamId".to_string()];
        let selected_voice = build_players_rounds_sequences(BuildPlayersRoundsSequencesOptions {
            match_data: &match_data,
            steam_ids: &steam_ids,
            rounds: &[],
            start_seconds_before_event: 2.0,
            end_seconds_after_event: 3.0,
            settings: VideoSequenceSettings {
                player_voices_enabled: true,
                ..Default::default()
            },
            first_sequence_number: 1,
            voice_steam_ids: Some(&voice_ids),
        });
        assert!(selected_voice[0].player_voices_enabled);
        assert!(!selected_voice[0].players_options[0].is_voice_enabled);
        assert!(selected_voice[0].players_options[1].is_voice_enabled);

        let empty_voice: [String; 0] = [];
        let disabled_voice = build_players_rounds_sequences(BuildPlayersRoundsSequencesOptions {
            match_data: &match_data,
            steam_ids: &steam_ids,
            rounds: &[],
            start_seconds_before_event: 2.0,
            end_seconds_after_event: 3.0,
            settings: VideoSequenceSettings {
                player_voices_enabled: true,
                ..Default::default()
            },
            first_sequence_number: 1,
            voice_steam_ids: Some(&empty_voice),
        });
        assert!(!disabled_voice[0].player_voices_enabled);
        assert_eq!(
            disabled_voice[0]
                .players_options
                .iter()
                .map(|o| o.is_voice_enabled)
                .collect::<Vec<_>>(),
            vec![false, false]
        );
    }
}
