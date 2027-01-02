// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sort-sequences-by-start-tick.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sort-sequences-by-start-tick.test.ts

use super::types::Sequence;

pub fn sort_sequences_by_start_tick(sequences: &[Sequence]) -> Vec<Sequence> {
    let mut sorted = sequences.to_vec();
    sorted.sort_by(|current, next| {
        current
            .start_tick
            .cmp(&next.start_tick)
            .then_with(|| current.number.cmp(&next.number))
    });
    sorted
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::sort_sequences_by_number::sort_sequences_by_number;

    fn stub_sequence(number: u32, start_tick: i64) -> Sequence {
        Sequence {
            number,
            start_tick,
            end_tick: start_tick + 100,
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
    fn sorts_sequences_by_start_tick() {
        let sequences = [
            stub_sequence(1, 300),
            stub_sequence(2, 100),
            stub_sequence(3, 200),
        ];

        let sorted = sort_sequences_by_start_tick(&sequences);
        let numbers: Vec<u32> = sorted.iter().map(|s| s.number).collect();
        assert_eq!(numbers, vec![2, 3, 1]);

        let by_num = sort_sequences_by_number(&sorted);
        let by_num_ids: Vec<u32> = by_num.iter().map(|s| s.number).collect();
        assert_eq!(by_num_ids, vec![1, 2, 3]);
    }

    #[test]
    fn breaks_start_tick_ties_by_number() {
        let sequences = [
            stub_sequence(3, 100),
            stub_sequence(1, 100),
            stub_sequence(2, 50),
        ];

        let sorted = sort_sequences_by_start_tick(&sequences);
        let numbers: Vec<u32> = sorted.iter().map(|s| s.number).collect();
        assert_eq!(numbers, vec![2, 1, 3]);
    }
}
