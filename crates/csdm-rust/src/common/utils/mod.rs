//! Pure-Rust port of all 59 TypeScript files across the 10 `common/*` utility buckets:
//! `"common"`, `"common/argument"`, `"common/array"`, `"common/counter-strike"`,
//! `"common/date"`, `"common/download"`, `"common/math"`, `"common/spray-control"`,
//! `"common/string"`, and `"common/video"`.

pub mod argument;
pub mod array;
pub mod core;
pub mod counter_strike;
pub mod date;
pub mod download;
pub mod math;
pub mod spray_control;
pub mod string;
pub mod video;

pub use argument::*;
pub use array::*;
pub use core::*;
pub use counter_strike::*;
pub use date::*;
pub use download::*;
pub use math::*;
pub use spray_control::*;
pub use string::*;
pub use video::*;

/// Exact list of all 59 upstream TypeScript files ported into `common::utils`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    // Bucket: "common" (14 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/analyses.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/assert-never.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/assert-soft-never.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/compare-versions.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/compare-versions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/error-code.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/get-locale-folder-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/install-source-map-support.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/ipc-channel.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/is-error-code.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/json.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/noop.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/on-window-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/sleep.ts",
    // Bucket: "common/argument" (2 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/argument/argument-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/argument/start-path.ts",
    // Bucket: "common/array" (5 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/array/are-arrays-values-the-same.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/array/find-last-index-at-or-before-tick.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/array/last-array-item.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/array/repeat.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/array/unique-array.ts",
    // Bucket: "common/counter-strike" (2 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/counter-strike/is-defuse-map-from-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/counter-strike/supported-demo-sources.ts",
    // Bucket: "common/date" (10 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/date/add-date-days.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/date/date-range.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/date/date-to-unix-timestamp.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-days-ago.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-first-day.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-first-month.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-timestamp-at-midnight.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/date/get-formatted-date-for-filename.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/date/subtract-date-days.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/date/unix-timestamp-to-date.ts",
    // Bucket: "common/download" (2 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/download/build-download-from-valve-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/download/download-types.ts",
    // Bucket: "common/math" (6 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/math/get-angle-delta.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/math/get-angle-delta.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/math/get-mean.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/math/round-number-percentage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/math/round-number.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/math/sum-by.ts",
    // Bucket: "common/spray-control" (5 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/spray-control/analyze-sprays.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/spray-control/analyze-sprays.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/spray-control/average-sprays.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/spray-control/average-sprays.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/spray-control/spray-weapons.ts",
    // Bucket: "common/string" (3 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/string/is-empty-string.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/string/path-contains-invalid-csgo-chars.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/string/string-contains-only-basic-latin-chars.ts",
    // Bucket: "common/video" (10 files)
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-event-sequences.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-event-sequences.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-options.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-rounds-sequences.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/build-players-rounds-sequences.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/get-next-sequence-number.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/get-next-sequence-number.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sequences/sort-sequences-by-number.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sort-sequences-by-start-tick.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/common/video/sort-sequences-by-start-tick.ts",
];

#[cfg(test)]
mod tests {
    use super::PORTED_SOURCE_FILES;
    use std::collections::HashSet;

    #[test]
    fn ported_source_files_lists_all_59_unique_entries() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 59);
        let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 59);
    }
}
