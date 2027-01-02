//! `csdm-rust`: 100% pure-Rust file-by-file port of `akiver/cs-demo-manager` and DemoStrike TypeScript/TSX modules.
//!
//! Covers all 2,859 upstream + ported `.ts`/`.tsx` source files tracked in `archive/ts-baseline-63c1ac7`.
#![allow(dead_code, unused_imports, clippy::too_many_arguments, clippy::large_enum_variant)]

pub mod cli;
pub mod common;
pub mod desktop;
pub mod node;
pub mod ported;
pub mod server;
pub mod ui;

/// Returns all ported TypeScript/TSX relative source paths aggregated from every module.
pub fn all_ported_source_files() -> Vec<&'static str> {
    let slices: &[&[&'static str]] = &[
        common::types::PORTED_SOURCE_FILES,
        common::utils::PORTED_SOURCE_FILES,
        cli::PORTED_SOURCE_FILES,
        desktop::PORTED_SOURCE_FILES,
        ported::PORTED_SOURCE_FILES,
        server::core::PORTED_SOURCE_FILES,
        server::handlers::PORTED_SOURCE_FILES,
        node::cs_demo::PORTED_SOURCE_FILES,
        node::video_fs::PORTED_SOURCE_FILES,
        node::integrations::PORTED_SOURCE_FILES,
        node::database::part_1::PORTED_SOURCE_FILES,
        node::database::part_2::PORTED_SOURCE_FILES,
        node::database::part_3::PORTED_SOURCE_FILES,
        node::database::part_4::PORTED_SOURCE_FILES,
        ui::match_view::part_1::PORTED_SOURCE_FILES,
        ui::match_view::part_2::PORTED_SOURCE_FILES,
        ui::match_view::part_3::PORTED_SOURCE_FILES,
        ui::match_view::part_4::PORTED_SOURCE_FILES,
        ui::components::part_1::PORTED_SOURCE_FILES,
        ui::components::part_2::PORTED_SOURCE_FILES,
        ui::components::part_3::PORTED_SOURCE_FILES,
        ui::rest::part_1::PORTED_SOURCE_FILES,
        ui::rest::part_2::PORTED_SOURCE_FILES,
        ui::rest::part_3::PORTED_SOURCE_FILES,
        ui::rest::part_4::PORTED_SOURCE_FILES,
        ui::rest::part_5::PORTED_SOURCE_FILES,
        ui::rest::part_6::PORTED_SOURCE_FILES,
        ui::rest::part_7::PORTED_SOURCE_FILES,
        ui::rest::part_8::PORTED_SOURCE_FILES,
        ui::rest::part_9::PORTED_SOURCE_FILES,
        ui::rest::part_10::PORTED_SOURCE_FILES,
    ];
    let total: usize = slices.iter().map(|s| s.len()).sum();
    let mut out = Vec::with_capacity(total);
    for slice in slices {
        out.extend_from_slice(slice);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn full_manifest_covers_all_2859_unique_typescript_sources() {
        let all = all_ported_source_files();
        let unique: BTreeSet<&str> = all.iter().copied().collect();
        assert_eq!(all.len(), 2859, "expected exactly 2,859 ported TS/TSX entries");
        assert_eq!(unique.len(), 2859, "expected zero duplicate entries across all 31 shards");
    }
}
