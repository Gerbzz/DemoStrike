// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-event-sequences.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-event-sequences.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-options.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-rounds-sequences.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-rounds-sequences.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/get-next-sequence-number.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/get-next-sequence-number.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/sort-sequences-by-number.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sort-sequences-by-start-tick.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sort-sequences-by-start-tick.test.ts

pub mod build_players_event_sequences;
pub mod build_players_options;
pub mod build_players_rounds_sequences;
pub mod get_next_sequence_number;
pub mod sort_sequences_by_number;
pub mod sort_sequences_by_start_tick;
pub mod types;

pub use build_players_event_sequences::{
    BuildPlayersEventSequencesOptions, PlayerEventType, build_players_event_sequences,
};
pub use build_players_options::{BuildPlayersOptionsInput, build_players_options};
pub use build_players_rounds_sequences::{
    BuildPlayersRoundsSequencesOptions, build_players_rounds_sequences,
};
pub use get_next_sequence_number::get_next_sequence_number;
pub use sort_sequences_by_number::sort_sequences_by_number;
pub use sort_sequences_by_start_tick::sort_sequences_by_start_tick;
pub use types::{
    CustomCameraFocus, Perspective, PlayerCameraFocus, PlayerSequenceEvent, Sequence, SequenceKill,
    SequenceMatch, SequenceMatchPlayer, SequencePlayerOptions, SequenceRound,
    VideoSequenceSettings, is_valid_perspective, is_valid_player_sequence_event,
};
