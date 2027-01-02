// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-options.ts

use super::types::{SequenceMatchPlayer, SequencePlayerOptions};

pub struct BuildPlayersOptionsInput<'a> {
    pub players: &'a [SequenceMatchPlayer],
    /// Players whose kills must be highlighted in death notices.
    pub highlighted_steam_ids: &'a [String],
    /// Players whose voices must be heard. When `None`, falls back to `player_voices_enabled`.
    pub voice_steam_ids: Option<&'a [String]>,
    pub player_voices_enabled: bool,
}

fn get_voice_steam_ids(
    players: &[SequenceMatchPlayer],
    voice_steam_ids: Option<&[String]>,
    player_voices_enabled: bool,
) -> Vec<String> {
    if let Some(ids) = voice_steam_ids {
        return ids.to_vec();
    }

    if player_voices_enabled {
        players.iter().map(|player| player.steam_id.clone()).collect()
    } else {
        Vec::new()
    }
}

pub fn build_players_options(input: BuildPlayersOptionsInput<'_>) -> Vec<SequencePlayerOptions> {
    let enabled_voice_steam_ids = get_voice_steam_ids(
        input.players,
        input.voice_steam_ids,
        input.player_voices_enabled,
    );

    input
        .players
        .iter()
        .map(|player| SequencePlayerOptions {
            steam_id: player.steam_id.clone(),
            player_name: player.name.clone(),
            show_kill: true,
            highlight_kill: input
                .highlighted_steam_ids
                .iter()
                .any(|id| id == &player.steam_id),
            is_voice_enabled: enabled_voice_steam_ids
                .iter()
                .any(|id| id == &player.steam_id),
        })
        .collect()
}
