// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/get-next-sequence-number.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/get-next-sequence-number.test.ts

use super::types::Sequence;

pub fn get_next_sequence_number(sequences: &[Sequence]) -> u32 {
    sequences
        .iter()
        .map(|sequence| sequence.number)
        .max()
        .map(|highest| highest + 1)
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stub_sequence(number: u32) -> Sequence {
        Sequence {
            number,
            start_tick: 0,
            end_tick: 100,
            show_x_ray: true,
            show_assists: true,
            show_only_death_notices: true,
            players_options: vec![],
            player_cameras: vec![],
            cameras: vec![],
            player_voices_enabled: false,
            record_audio: true,
            death_notices_duration: 5.0,
            cfg: None,
        }
    }

    #[test]
    fn returns_1_when_empty() {
        assert_eq!(get_next_sequence_number(&[]), 1);
    }

    #[test]
    fn returns_highest_sequence_number_plus_1() {
        let sequences = [stub_sequence(1), stub_sequence(4), stub_sequence(2)];
        assert_eq!(get_next_sequence_number(&sequences), 5);
    }
}
