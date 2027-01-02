// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/is-valid-game.ts
use super::counter_strike::Game;

pub fn is_valid_game(game: &str) -> bool {
    Game::from_str_value(game).is_some()
}

pub fn is_valid_game_value(game: &serde_json::Value) -> bool {
    game.as_str().is_some_and(is_valid_game)
}
