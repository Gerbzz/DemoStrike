// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/are-arrays-values-the-same.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/find-last-index-at-or-before-tick.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/last-array-item.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/repeat.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/unique-array.ts

use std::collections::HashSet;
use std::hash::Hash;
use thiserror::Error;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/are-arrays-values-the-same.ts
pub fn are_arrays_values_the_same<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    a.iter().all(|value| b.contains(value))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/find-last-index-at-or-before-tick.ts
pub trait HasTick {
    fn tick(&self) -> i64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickItem {
    pub tick: i64,
}

impl HasTick for TickItem {
    fn tick(&self) -> i64 {
        self.tick
    }
}

/// Returns the index of the last item with a tick lower than or equal to the given tick, or `-1` if there is none.
/// Items must be sorted by tick in ascending order.
pub fn find_last_index_at_or_before_tick<T: HasTick>(items: &[T], tick: i64) -> isize {
    find_last_index_at_or_before_tick_by(items, tick, |item| item.tick())
        .map(|idx| idx as isize)
        .unwrap_or(-1)
}

/// Idiomatic `Option<usize>` binary search for the last item whose tick is `<= tick`.
/// Items must be sorted by tick in ascending order.
pub fn find_last_index_at_or_before_tick_by<T>(
    items: &[T],
    tick: i64,
    get_tick: impl Fn(&T) -> i64,
) -> Option<usize> {
    if items.is_empty() {
        return None;
    }

    let mut low: usize = 0;
    let mut high: usize = items.len() - 1;
    let mut index: Option<usize> = None;

    while low <= high {
        let middle = low + ((high - low) >> 1);
        if get_tick(&items[middle]) <= tick {
            index = Some(middle);
            low = middle + 1;
        } else if middle == 0 {
            break;
        } else {
            high = middle - 1;
        }
    }

    index
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/last-array-item.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("Array is empty")]
pub struct EmptyArrayError;

pub fn last_array_item<T>(array: &[T]) -> Result<&T, EmptyArrayError> {
    array.last().ok_or(EmptyArrayError)
}

pub fn last_array_item_mut<T>(array: &mut [T]) -> Result<&mut T, EmptyArrayError> {
    array.last_mut().ok_or(EmptyArrayError)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/repeat.ts
/// Return a Vec containing the passed value repeated `count` times.
pub fn repeat<T: Clone>(value: T, count: usize) -> Vec<T> {
    vec![value; count]
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/array/unique-array.ts
/// Return the unique values found in the passed slice, preserving first-seen order.
pub fn unique_array<T: Eq + Hash + Clone>(values: &[T]) -> Vec<T> {
    let mut seen = HashSet::with_capacity(values.len());
    let mut result = Vec::with_capacity(values.len());
    for value in values {
        if seen.insert(value) {
            result.push(value.clone());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrays_values_same() {
        assert!(are_arrays_values_the_same(&[1, 2, 3], &[3, 1, 2]));
        assert!(!are_arrays_values_the_same(&[1, 2], &[1, 2, 3]));
        assert!(!are_arrays_values_the_same(&[1, 2, 4], &[1, 2, 3]));
        assert!(are_arrays_values_the_same::<i32>(&[], &[]));
    }

    #[test]
    fn find_last_index_at_or_before_tick_handles_all_cases() {
        let empty: [TickItem; 0] = [];
        assert_eq!(find_last_index_at_or_before_tick(&empty, 100), -1);

        let items = [
            TickItem { tick: 10 },
            TickItem { tick: 20 },
            TickItem { tick: 20 },
            TickItem { tick: 50 },
        ];
        assert_eq!(find_last_index_at_or_before_tick(&items, 5), -1);
        assert_eq!(find_last_index_at_or_before_tick(&items, 10), 0);
        assert_eq!(find_last_index_at_or_before_tick(&items, 19), 0);
        assert_eq!(find_last_index_at_or_before_tick(&items, 20), 2);
        assert_eq!(find_last_index_at_or_before_tick(&items, 49), 2);
        assert_eq!(find_last_index_at_or_before_tick(&items, 50), 3);
        assert_eq!(find_last_index_at_or_before_tick(&items, 999), 3);
    }

    #[test]
    fn last_item_repeat_and_unique() {
        assert_eq!(last_array_item(&[10, 20, 30]), Ok(&30));
        assert_eq!(last_array_item::<i32>(&[]), Err(EmptyArrayError));

        assert_eq!(repeat("a", 3), vec!["a", "a", "a"]);
        assert_eq!(repeat(7, 0), Vec::<i32>::new());

        assert_eq!(unique_array(&[3, 1, 2, 1, 3, 4]), vec![3, 1, 2, 4]);
        assert_eq!(unique_array(&["a", "b", "a"]), vec!["a", "b"]);
    }
}
