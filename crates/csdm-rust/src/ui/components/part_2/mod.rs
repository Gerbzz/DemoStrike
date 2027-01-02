//! Pure-Rust port of shard `ui_components_part_2` (93 TypeScript/TSX component files).

pub mod dialogs;
pub mod dropdown_filter;
pub mod heatmap;
pub mod inputs;
pub mod misc;
pub mod types;

pub use dialogs::*;
pub use dropdown_filter::*;
pub use heatmap::*;
pub use inputs::*;
pub use misc::*;
pub use types::*;

/// Exact list of all 93 manifest source paths ported under `ui::components::part_2`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/dialog-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/export-matches-to-json-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/export-matches-xlsx-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/export-xlsx-options-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/exporting-to-xlsx-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/rename-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/select-actions-pov-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/select-pov-dialog.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/use-dialog.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/donate.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/active-filter-indicator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/analysis-status-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/demo-types-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/dropdown-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-category.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-group.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-selection.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-separator.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-value.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/game-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/game-modes-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/match-length-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/period-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/ranking-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/sources-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/tags-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/weapons-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/error-message.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/external-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/form/field-error.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/clamp-heatmap-time-range.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/clamp-heatmap-time-range.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/export-heatmap-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-context.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-events.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-filters.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-input-opacity.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-plant-phase-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-provider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-select-event.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-select-map.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-side-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-time-range-slider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/input-blur.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/input-radius.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/reset-zoom-button.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/help-tooltip.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/checkbox.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/color-picker.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/comment-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/database-name-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/file-or-directory-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/hostname-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/image-drop-zone.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/input-label.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/markdown-editor.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/milkdown-placeholder-plugin.ts",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/number-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/opacity-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/option-card.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/password-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/port-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/radio-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/radio/radio-group-tri-state.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/radio/radio-group.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/range-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/range-slider.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/search-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/seconds-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/opening-duel-result-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/perspective-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/players-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/radar-level-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/rounds-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/side-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/teams-select.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/weapon-types-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/switch.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/text-area.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/text-input-filter.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/text-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/username-input.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/kebab-menu.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/keyboard-keys.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/kill-feed-entry.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/last-match.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/last-matches.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/links.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/links/documentation-link.tsx",
    "rust-candidate/upstream/cs-demo-manager/src/ui/components/links/link.tsx",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ported_source_files_count_is_93_unique() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 93);
        let unique: std::collections::HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 93);
    }

    #[test]
    fn serde_json_roundtrip_smoke_test() {
        let mut selected = std::collections::BTreeSet::new();
        selected.insert(SheetName::General.form_field_name().to_owned());
        let xlsx = ExportMatchesAsXlsxState::new(vec![ExportMatchSummary {
            checksum: "chk-1".to_owned(),
            name: "Match 1".to_owned(),
        }]);
        let payload = xlsx.build_payload(&XlsxOptionsSelection {
            output_kind: XlsxOutputKind::File,
            output_path: "out.xlsx".to_owned(),
            selected_fields: selected,
        });
        let encoded = serde_json::to_string(&payload).unwrap();
        let decoded: ExportMatchesToXlsxPayload = serde_json::from_str(&encoded).unwrap();
        assert_eq!(payload, decoded);
    }
}
