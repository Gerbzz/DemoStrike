//! Pure-Rust models, presets, and filter state machines for `ui/components/dropdown-filter/*`.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use super::types::{
    parse_utc_datetime, toggle_item, AnalysisStatusFilter, ComponentError, DemoSource, DemoType,
    Direction, Game, GameMode, RankingFilter, WeaponName,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/active-filter-indicator.tsx

/// Visual indicator dot signaling an active filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActiveFilterIndicator {
    pub visible: bool,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-separator.tsx

/// Visual separator line between filter sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FilterSeparator;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-group.tsx

/// Container group with accessible label linkage and vertical/horizontal layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterGroupProps {
    pub id: String,
    pub name: String,
    pub direction: Direction,
    pub has_actions: bool,
}

impl FilterGroupProps {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            direction: Direction::Vertical,
            has_actions: false,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-category.tsx

/// Scrollable filter category wrapping a `FilterGroup` (max height 150px).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterCategoryProps {
    pub name: String,
    pub max_height_px: u32,
    pub has_actions: bool,
}

impl FilterCategoryProps {
    pub const DEFAULT_MAX_HEIGHT_PX: u32 = 150;

    pub fn new(name: impl Into<String>, has_actions: bool) -> Self {
        Self {
            name: name.into(),
            max_height_px: Self::DEFAULT_MAX_HEIGHT_PX,
            has_actions,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-selection.tsx

/// Bulk selection action bar (`All` / `None`) with optional active indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterSelectionProps {
    pub has_active_filter: bool,
    pub select_all_label: &'static str,
    pub deselect_all_label: &'static str,
}

impl FilterSelectionProps {
    pub fn new(has_active_filter: bool) -> Self {
        Self {
            has_active_filter,
            select_all_label: "All",
            deselect_all_label: "None",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/filter-value.tsx

/// Selectable chip button inside a filter category or group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterValueProps {
    pub label: String,
    pub is_selected: bool,
    pub title: Option<String>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/dropdown-filter.tsx

/// Dropdown filter popover state machine handling toggle, disabled guard, and outside click.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DropdownFilterState {
    pub is_opened: bool,
    pub is_disabled: bool,
    pub has_active_filter: bool,
}

impl DropdownFilterState {
    pub fn new(is_disabled: bool, has_active_filter: bool) -> Self {
        Self {
            is_opened: false,
            is_disabled,
            has_active_filter,
        }
    }

    pub fn toggle(&mut self) {
        if self.is_disabled {
            return;
        }
        self.is_opened = !self.is_opened;
    }

    /// Handles an outside click; returns `true` when event propagation should be stopped.
    pub fn on_outside_click(&mut self) -> bool {
        if !self.is_opened {
            return false;
        }
        self.is_opened = false;
        true
    }
}

/// Generic option pair used by dropdown filters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterOption<T> {
    pub value: T,
    pub label: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/analysis-status-select.tsx

/// State/model for `AnalysisStatusSelect`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalysisStatusSelectModel {
    pub selected_status: Option<AnalysisStatusFilter>,
}

impl AnalysisStatusSelectModel {
    pub fn options() -> Vec<FilterOption<AnalysisStatusFilter>> {
        vec![
            FilterOption {
                value: AnalysisStatusFilter::All,
                label: "All".to_owned(),
            },
            FilterOption {
                value: AnalysisStatusFilter::NotInDatabase,
                label: "Not in database".to_owned(),
            },
            FilterOption {
                value: AnalysisStatusFilter::Pending,
                label: "Pending".to_owned(),
            },
            FilterOption {
                value: AnalysisStatusFilter::InProgress,
                label: "In progress".to_owned(),
            },
            FilterOption {
                value: AnalysisStatusFilter::InDatabase,
                label: "In database".to_owned(),
            },
            FilterOption {
                value: AnalysisStatusFilter::Error,
                label: "Error".to_owned(),
            },
        ]
    }

    /// Mirrors upstream `selectedStatus !== AnalysisStatusFilter.All`.
    pub fn has_active_filter(&self) -> bool {
        self.selected_status != Some(AnalysisStatusFilter::All)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/demo-types-filter.tsx

/// State/model for `DemoTypesFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DemoTypesFilterModel {
    pub selected_types: Vec<DemoType>,
}

impl DemoTypesFilterModel {
    pub fn options() -> Vec<FilterOption<DemoType>> {
        vec![
            FilterOption {
                value: DemoType::Gotv,
                label: "GOTV".to_owned(),
            },
            FilterOption {
                value: DemoType::Pov,
                label: "POV".to_owned(),
            },
        ]
    }

    pub fn toggle(&mut self, demo_type: DemoType) {
        self.selected_types = toggle_item(&self.selected_types, demo_type);
    }

    pub fn select_all(&mut self) {
        self.selected_types = vec![DemoType::Gotv, DemoType::Pov];
    }

    pub fn deselect_all(&mut self) {
        self.selected_types.clear();
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/game-filter.tsx

/// State/model for `GameFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GameFilterModel {
    pub options: Vec<FilterOption<Game>>,
    pub selected_games: Vec<Game>,
}

impl GameFilterModel {
    pub fn toggle(&mut self, game: Game) {
        self.selected_games = toggle_item(&self.selected_games, game);
    }

    pub fn select_all(&mut self) {
        self.selected_games = self.options.iter().map(|opt| opt.value).collect();
    }

    pub fn deselect_all(&mut self) {
        self.selected_games.clear();
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/game-modes-filter.tsx

/// State/model for `GameModesFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GameModesFilterModel {
    pub selected_game_modes: Vec<GameMode>,
}

impl GameModesFilterModel {
    pub const SUPPORTED_MODES: &'static [GameMode] = &[
        GameMode::Premier,
        GameMode::Competitive,
        GameMode::Scrimmage5V5,
        GameMode::Scrimmage2V2,
        GameMode::Casual,
    ];

    pub fn toggle(&mut self, mode: GameMode) {
        self.selected_game_modes = toggle_item(&self.selected_game_modes, mode);
    }

    pub fn select_all(&mut self) {
        self.selected_game_modes = Self::SUPPORTED_MODES.to_vec();
    }

    pub fn deselect_all(&mut self) {
        self.selected_game_modes.clear();
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/match-length-filter.tsx

/// Option in `MatchLengthFilter` (`MR 8` = 16, `MR 12` = 24, `MR 15` = 30).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchLengthOption {
    pub max_round: u32,
    pub name: String,
}

/// State/model for `MatchLengthFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MatchLengthFilterModel {
    pub selected_max_rounds: Vec<u32>,
}

impl MatchLengthFilterModel {
    pub fn options() -> Vec<MatchLengthOption> {
        vec![
            MatchLengthOption {
                max_round: 16,
                name: "MR 8".to_owned(),
            },
            MatchLengthOption {
                max_round: 24,
                name: "MR 12".to_owned(),
            },
            MatchLengthOption {
                max_round: 30,
                name: "MR 15".to_owned(),
            },
        ]
    }

    pub fn toggle(&mut self, max_round: u32) {
        self.selected_max_rounds = toggle_item(&self.selected_max_rounds, max_round);
    }

    pub fn select_all(&mut self) {
        self.selected_max_rounds = Self::options().into_iter().map(|opt| opt.max_round).collect();
    }

    pub fn deselect_all(&mut self) {
        self.selected_max_rounds.clear();
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/period-filter.tsx

/// Preset definition in `PeriodFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeriodPreset {
    pub name: String,
    pub label: String,
    pub days_ago: Option<i64>,
}

/// Computed date range emitted by `PeriodFilter` presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeriodDateRange {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
}

/// All 8 built-in period presets matching upstream `usePeriodPresets`.
pub fn period_presets() -> Vec<PeriodPreset> {
    vec![
        PeriodPreset {
            name: "all-time".to_owned(),
            label: "All time".to_owned(),
            days_ago: None,
        },
        PeriodPreset {
            name: "today".to_owned(),
            label: "Today".to_owned(),
            days_ago: Some(0),
        },
        PeriodPreset {
            name: "last-week".to_owned(),
            label: "Last week".to_owned(),
            days_ago: Some(7),
        },
        PeriodPreset {
            name: "last-month".to_owned(),
            label: "Last month".to_owned(),
            days_ago: Some(30),
        },
        PeriodPreset {
            name: "last-3-month".to_owned(),
            label: "Last 3 month".to_owned(),
            days_ago: Some(90),
        },
        PeriodPreset {
            name: "last-year".to_owned(),
            label: "Last year".to_owned(),
            days_ago: Some(365),
        },
        PeriodPreset {
            name: "last-2-years".to_owned(),
            label: "Last 2 years".to_owned(),
            days_ago: Some(365 * 2),
        },
        PeriodPreset {
            name: "last-5-years".to_owned(),
            label: "Last 5 years".to_owned(),
            days_ago: Some(365 * 5),
        },
    ]
}

/// Resolves the currently active preset for `start_date` relative to `now`.
pub fn resolve_selected_period_preset(
    start_date: Option<&str>,
    now: DateTime<Utc>,
) -> Result<Option<PeriodPreset>, ComponentError> {
    let presets = period_presets();
    let Some(raw) = start_date.filter(|s| !s.is_empty()) else {
        return Ok(presets.into_iter().next());
    };
    let parsed = parse_utc_datetime(raw)?;
    let diff_days = (now - parsed).num_days().abs();
    Ok(presets
        .into_iter()
        .find(|preset| preset.days_ago == Some(diff_days)))
}

/// Computes the emitted date range when clicking a `PeriodPreset`.
/// Returns `Ok(None)` when disabled or when selecting `all-time` (`days_ago == None`).
pub fn apply_period_preset(
    preset: &PeriodPreset,
    now: DateTime<Utc>,
    is_disabled: bool,
) -> Option<PeriodDateRange> {
    if is_disabled {
        return None;
    }
    let days_ago = preset.days_ago?;
    Some(PeriodDateRange {
        from: now - Duration::days(days_ago),
        to: now + Duration::days(1),
    })
}

/// Formats the footer range string when both `start_date` and `end_date` are present.
pub fn format_period_footer_range(
    start_date: Option<&str>,
    end_date: Option<&str>,
) -> Result<Option<String>, ComponentError> {
    match (start_date, end_date) {
        (Some(start), Some(end)) if !start.is_empty() && !end.is_empty() => {
            let s = parse_utc_datetime(start)?;
            let e = parse_utc_datetime(end)?;
            Ok(Some(format!("{} - {}", s.format("%Y-%m-%d"), e.format("%Y-%m-%d"))))
        }
        _ => Ok(None),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/ranking-select.tsx

/// State/model for `RankingSelect`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RankingSelectModel {
    pub selected_ranking: RankingFilter,
}

impl RankingSelectModel {
    pub fn options() -> Vec<FilterOption<RankingFilter>> {
        vec![
            FilterOption {
                value: RankingFilter::All,
                label: "All".to_owned(),
            },
            FilterOption {
                value: RankingFilter::Ranked,
                label: "Ranked".to_owned(),
            },
            FilterOption {
                value: RankingFilter::Unranked,
                label: "Unranked".to_owned(),
            },
        ]
    }

    pub fn has_active_filter(&self) -> bool {
        self.selected_ranking != RankingFilter::All
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/sources-filter.tsx

/// State/model for `SourcesFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SourcesFilterModel {
    pub sources: Vec<FilterOption<DemoSource>>,
    pub selected_sources: Vec<DemoSource>,
}

impl SourcesFilterModel {
    pub fn toggle(&mut self, source: DemoSource) {
        self.selected_sources = toggle_item(&self.selected_sources, source);
    }

    pub fn select_all(&mut self) {
        self.selected_sources = self.sources.iter().map(|s| s.value).collect();
    }

    pub fn deselect_all(&mut self) {
        self.selected_sources.clear();
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/tags-filter.tsx

/// Tag item with color indicator swatch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagOption {
    pub id: String,
    pub name: String,
    pub color: String,
}

/// Color swatch indicator rendered beside each tag label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorIndicator {
    pub color: String,
    pub size_px: u32,
}

impl ColorIndicator {
    pub const DEFAULT_SIZE_PX: u32 = 12;

    pub fn new(color: impl Into<String>) -> Self {
        Self {
            color: color.into(),
            size_px: Self::DEFAULT_SIZE_PX,
        }
    }
}

/// State/model for `TagsFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TagsFilterModel {
    pub title: Option<String>,
    pub tags: Vec<TagOption>,
    pub selected_tag_ids: Vec<String>,
}

impl TagsFilterModel {
    pub fn effective_title(&self) -> &str {
        self.title.as_deref().unwrap_or("Tags")
    }

    pub fn toggle(&mut self, tag_id: &str) {
        self.selected_tag_ids = toggle_item(&self.selected_tag_ids, tag_id.to_owned());
    }

    pub fn select_all(&mut self) {
        self.selected_tag_ids = self.tags.iter().map(|t| t.id.clone()).collect();
    }

    pub fn deselect_all(&mut self) {
        self.selected_tag_ids.clear();
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown-filter/weapons-filter.tsx

/// State/model for `WeaponsFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WeaponsFilterModel {
    pub weapons: Vec<WeaponName>,
    pub selected_weapons: Vec<WeaponName>,
}

impl WeaponsFilterModel {
    pub fn toggle(&mut self, weapon: WeaponName) {
        self.selected_weapons = toggle_item(&self.selected_weapons, weapon);
    }

    pub fn select_all(&mut self) {
        self.selected_weapons = self.weapons.clone();
    }

    pub fn deselect_all(&mut self) {
        self.selected_weapons.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropdown_filter_toggle_and_outside_click() {
        let mut dd = DropdownFilterState::new(false, true);
        assert!(!dd.on_outside_click());
        dd.toggle();
        assert!(dd.is_opened);
        assert!(dd.on_outside_click());
        assert!(!dd.is_opened);

        dd.is_disabled = true;
        dd.toggle();
        assert!(!dd.is_opened);
    }

    #[test]
    fn analysis_status_ranking_and_match_length() {
        assert!(!(AnalysisStatusSelectModel {
            selected_status: Some(AnalysisStatusFilter::All)
        })
        .has_active_filter());
        assert!((AnalysisStatusSelectModel {
            selected_status: Some(AnalysisStatusFilter::Pending)
        })
        .has_active_filter());
        assert!((AnalysisStatusSelectModel {
            selected_status: None
        })
        .has_active_filter());

        let ranking = RankingSelectModel {
            selected_ranking: RankingFilter::Ranked,
        };
        assert!(ranking.has_active_filter());

        let mut length = MatchLengthFilterModel::default();
        length.select_all();
        assert_eq!(length.selected_max_rounds, vec![16, 24, 30]);
        length.toggle(24);
        assert_eq!(length.selected_max_rounds, vec![16, 30]);
        length.deselect_all();
        assert!(length.selected_max_rounds.is_empty());
    }

    #[test]
    fn period_presets_resolve_and_range() {
        let now = DateTime::parse_from_rfc3339("2026-06-15T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let presets = period_presets();
        assert_eq!(presets.len(), 8);

        let all_time = resolve_selected_period_preset(None, now).unwrap().unwrap();
        assert_eq!(all_time.name, "all-time");
        assert!(apply_period_preset(&all_time, now, false).is_none());

        let week = resolve_selected_period_preset(Some("2026-06-08T00:00:00Z"), now)
            .unwrap()
            .unwrap();
        assert_eq!(week.name, "last-week");
        let range = apply_period_preset(&week, now, false).unwrap();
        assert_eq!((range.to - range.from).num_days(), 8);
        assert!(apply_period_preset(&week, now, true).is_none());

        let footer = format_period_footer_range(Some("2026-06-08"), Some("2026-06-16")).unwrap();
        assert_eq!(footer.as_deref(), Some("2026-06-08 - 2026-06-16"));
    }

    #[test]
    fn tags_sources_weapons_and_modes_filters() {
        let mut tags = TagsFilterModel {
            title: None,
            tags: vec![
                TagOption {
                    id: "t1".to_owned(),
                    name: "Clutch".to_owned(),
                    color: "#ff0000".to_owned(),
                },
                TagOption {
                    id: "t2".to_owned(),
                    name: "Ace".to_owned(),
                    color: "#00ff00".to_owned(),
                },
            ],
            selected_tag_ids: vec![],
        };
        assert_eq!(tags.effective_title(), "Tags");
        tags.select_all();
        assert_eq!(tags.selected_tag_ids, vec!["t1", "t2"]);
        tags.toggle("t1");
        assert_eq!(tags.selected_tag_ids, vec!["t2"]);

        let mut modes = GameModesFilterModel::default();
        modes.select_all();
        assert_eq!(modes.selected_game_modes.len(), 5);
        let mut weapons = WeaponsFilterModel {
            weapons: vec![WeaponName::new("AK-47"), WeaponName::new("AWP")],
            selected_weapons: vec![],
        };
        weapons.toggle(WeaponName::new("AK-47"));
        assert_eq!(weapons.selected_weapons, vec![WeaponName::new("AK-47")]);
    }
}
