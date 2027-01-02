// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/sort-sequences-by-number.ts

use super::types::Sequence;

pub fn sort_sequences_by_number(sequences: &[Sequence]) -> Vec<Sequence> {
    let mut sorted = sequences.to_vec();
    sorted.sort_by_key(|sequence| sequence.number);
    sorted
}
