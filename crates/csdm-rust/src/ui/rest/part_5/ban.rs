//! Pure-Rust port of `ui/ban/**` (11 upstream `.ts`/`.tsx` files).

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/ban-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/ban-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/ban-per-competitive-rank-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/ban-per-date-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/ban-per-premier-rank-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/ban-stats.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/last-bans.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/no-ban-message.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/stats/no-stats.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/use-ban-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/ban/use-ignored-steam-accounts.ts

use super::types::{
    BannedSteamAccount, CompetitiveRank, IgnoredSteamAccount, Status, build_player_path,
    date_to_unix_timestamp, format_date_only, get_date_first_day, get_premier_rank_tier,
    parse_iso_datetime_utc, pluralize_f64, round_number,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Action types matching `ui/ban/ban-actions.ts` and external `initializeAppSuccess`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum BanAction {
    #[serde(rename = "app/initializeSuccess")]
    InitializeAppSuccess {
        ignored_steam_accounts: Vec<IgnoredSteamAccount>,
    },
    #[serde(rename = "ban/ignoredAccount/addSuccess")]
    AddIgnoredSteamAccountSuccess { account: IgnoredSteamAccount },
    #[serde(rename = "ban/ignoredAccount/deleteSuccess")]
    DeleteIgnoredSteamAccountSuccess { account: IgnoredSteamAccount },
}

/// Redux slice state matching `BanState` in `ui/ban/ban-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanState {
    pub ignored_accounts: Vec<IgnoredSteamAccount>,
}

/// Pure reducer port of `banReducer` in `ui/ban/ban-reducer.ts`.
pub fn ban_reducer(state: &BanState, action: BanAction) -> BanState {
    let mut next = state.clone();
    match action {
        BanAction::InitializeAppSuccess {
            ignored_steam_accounts,
        } => {
            next.ignored_accounts = ignored_steam_accounts;
        }
        BanAction::AddIgnoredSteamAccountSuccess { account } => {
            if !next
                .ignored_accounts
                .iter()
                .any(|existing| existing.steam_id == account.steam_id)
            {
                next.ignored_accounts.push(account);
            }
        }
        BanAction::DeleteIgnoredSteamAccountSuccess { account } => {
            next.ignored_accounts
                .retain(|existing| existing.steam_id != account.steam_id);
        }
    }
    next
}

/// Selector port of `useBanState` (`ui/ban/use-ban-state.ts`).
pub fn select_ban_state(state: &BanState) -> &BanState {
    state
}

/// Selector port of `useIgnoredSteamAccounts` (`ui/ban/use-ignored-steam-accounts.ts`).
pub fn select_ignored_steam_accounts(state: &BanState) -> &[IgnoredSteamAccount] {
    &state.ignored_accounts
}

/// Message descriptor matching `NoBanMessage` (`ui/ban/stats/no-ban-message.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoBanMessageModel {
    pub message: String,
}

impl Default for NoBanMessageModel {
    fn default() -> Self {
        Self {
            message: "No bans yet".to_string(),
        }
    }
}

/// Message descriptor matching `NoStats` (`ui/ban/stats/no-stats.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoStatsModel {
    pub message: String,
}

impl Default for NoStatsModel {
    fn default() -> Self {
        Self {
            message: "No VAC ban stats to show, you must analyze demos to generate stats."
                .to_string(),
        }
    }
}

/// Single account card in `LastBans` (`ui/ban/stats/last-bans.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastBanEntry {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date_label: String,
    pub profile_path: String,
}

/// View model matching `LastBans` (capped to the first 8 accounts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastBansViewModel {
    pub title: String,
    pub entries: Vec<LastBanEntry>,
    pub empty_message: Option<NoBanMessageModel>,
}

/// Builds `LastBansViewModel` from banned accounts, mirroring `bannedAccounts.slice(0, 8)`.
pub fn build_last_bans_view_model(banned_accounts: &[BannedSteamAccount]) -> LastBansViewModel {
    let entries: Vec<LastBanEntry> = banned_accounts
        .iter()
        .take(8)
        .map(|account| LastBanEntry {
            steam_id: account.steam_id.clone(),
            name: account.name.clone(),
            avatar: account.avatar.clone(),
            last_ban_date_label: format_date_only(&account.last_ban_date),
            profile_path: build_player_path(&account.steam_id),
        })
        .collect();

    let empty_message = if entries.is_empty() {
        Some(NoBanMessageModel::default())
    } else {
        None
    };

    LastBansViewModel {
        title: "Last bans".to_string(),
        entries,
        empty_message,
    }
}

/// Bar entry for `BanPerCompetitiveRankChart`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitiveRankBar {
    pub rank: CompetitiveRank,
    pub rank_name: String,
    pub banned_count: usize,
    pub height_pct: f64,
    pub tooltip: Option<String>,
}

/// Chart view model matching `BanPerCompetitiveRankChart`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanPerCompetitiveRankChartModel {
    pub title: String,
    pub max_banned_count: usize,
    pub bars: Vec<CompetitiveRankBar>,
    pub empty_message: Option<NoBanMessageModel>,
}

/// Builds `BanPerCompetitiveRankChartModel`, ignoring Premier ranks (`> GlobalElite`).
pub fn build_ban_per_competitive_rank_chart(
    banned_accounts: &[BannedSteamAccount],
) -> BanPerCompetitiveRankChartModel {
    let mut counts: BTreeMap<CompetitiveRank, usize> = BTreeMap::new();
    for account in banned_accounts {
        if account.rank > CompetitiveRank::GlobalElite.as_i32() {
            continue;
        }
        if let Some(rank) = CompetitiveRank::from_i32(account.rank) {
            *counts.entry(rank).or_insert(0) += 1;
        }
    }

    if counts.is_empty() {
        return BanPerCompetitiveRankChartModel {
            title: "Ban per competitive rank".to_string(),
            max_banned_count: 0,
            bars: Vec::new(),
            empty_message: Some(NoBanMessageModel::default()),
        };
    }

    let max_banned_count = counts.values().copied().max().unwrap_or(0);
    let bars = CompetitiveRank::ALL
        .iter()
        .map(|&rank| {
            let banned_count = counts.get(&rank).copied().unwrap_or(0);
            let rank_name = rank.display_name().to_string();
            let height_pct = if max_banned_count > 0 && banned_count > 0 {
                (banned_count as f64 / max_banned_count as f64) * 100.0
            } else {
                0.0
            };
            let tooltip = if banned_count > 0 {
                Some(format!("{rank_name}: {banned_count}"))
            } else {
                None
            };
            CompetitiveRankBar {
                rank,
                rank_name,
                banned_count,
                height_pct,
                tooltip,
            }
        })
        .collect();

    BanPerCompetitiveRankChartModel {
        title: "Ban per competitive rank".to_string(),
        max_banned_count,
        bars,
        empty_message: None,
    }
}

/// Bar entry for `BanPerPremierRankChart`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRankBar {
    pub tier: i32,
    pub display_rank_value: i32,
    pub banned_count: usize,
    pub height_pct: f64,
    pub tooltip: Option<String>,
}

/// Chart view model matching `BanPerPremierRankChart`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanPerPremierRankChartModel {
    pub title: String,
    pub max_banned_count: usize,
    pub bars: Vec<PremierRankBar>,
    pub empty_message: Option<NoBanMessageModel>,
}

/// Builds `BanPerPremierRankChartModel`, including only Premier ranks (`> GlobalElite`).
pub fn build_ban_per_premier_rank_chart(
    banned_accounts: &[BannedSteamAccount],
) -> BanPerPremierRankChartModel {
    let mut counts: BTreeMap<i32, usize> = BTreeMap::new();
    for account in banned_accounts {
        if account.rank <= CompetitiveRank::GlobalElite.as_i32() {
            continue;
        }
        let tier = get_premier_rank_tier(account.rank);
        *counts.entry(tier).or_insert(0) += 1;
    }

    if counts.is_empty() {
        return BanPerPremierRankChartModel {
            title: "Ban per Premier rank".to_string(),
            max_banned_count: 0,
            bars: Vec::new(),
            empty_message: Some(NoBanMessageModel::default()),
        };
    }

    let max_banned_count = counts.values().copied().max().unwrap_or(0);
    let bars = (0..=6)
        .map(|tier| {
            let banned_count = counts.get(&tier).copied().unwrap_or(0);
            let height_pct = if max_banned_count > 0 && banned_count > 0 {
                (banned_count as f64 / max_banned_count as f64) * 100.0
            } else {
                0.0
            };
            let tooltip = if banned_count > 0 {
                Some(format!("Tier {tier}: {banned_count}"))
            } else {
                None
            };
            PremierRankBar {
                tier,
                display_rank_value: tier * 1000 * 5,
                banned_count,
                height_pct,
                tooltip,
            }
        })
        .collect();

    BanPerPremierRankChartModel {
        title: "Ban per Premier rank".to_string(),
        max_banned_count,
        bars,
        empty_message: None,
    }
}

/// Monthly data point in `BanPerDateChart`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanPerMonthPoint {
    pub month_timestamp: i64,
    pub label: String,
    pub count: usize,
}

/// Declarative chart configuration mirroring ECharts `option` in `ban-per-date-chart.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanPerDateChartOption {
    pub color: String,
    pub x_axis_name: String,
    pub y_axis_name: String,
    pub series_name: String,
    pub y_min: usize,
    pub y_max: usize,
    pub mark_line_y: f64,
    pub symbol_size: (u32, u32),
    pub data_zoom_inside: bool,
    pub points: Vec<BanPerMonthPoint>,
}

/// Chart view model matching `BanPerDateChart`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanPerDateChartModel {
    pub title: String,
    pub option: Option<BanPerDateChartOption>,
    pub empty_message: Option<NoBanMessageModel>,
}

/// Builds `BanPerDateChartModel` by bucketing bans onto the first day of each UTC month.
pub fn build_ban_per_date_chart(banned_accounts: &[BannedSteamAccount]) -> BanPerDateChartModel {
    let mut ban_per_month: BTreeMap<i64, (String, usize)> = BTreeMap::new();
    for account in banned_accounts {
        let Some(dt) = parse_iso_datetime_utc(&account.last_ban_date) else {
            continue;
        };
        let first_day = get_date_first_day(dt);
        let month_ts = date_to_unix_timestamp(first_day);
        let label = first_day.format("%Y-%m").to_string();
        ban_per_month
            .entry(month_ts)
            .and_modify(|entry| entry.1 += 1)
            .or_insert((label, 1));
    }

    if ban_per_month.is_empty() {
        return BanPerDateChartModel {
            title: "Ban count over time".to_string(),
            option: None,
            empty_message: Some(NoBanMessageModel::default()),
        };
    }

    let points: Vec<BanPerMonthPoint> = ban_per_month
        .into_iter()
        .map(|(month_timestamp, (label, count))| BanPerMonthPoint {
            month_timestamp,
            label,
            count,
        })
        .collect();

    let min_ban_count = points.iter().map(|p| p.count).min().unwrap_or(0);
    let max_ban_count = points.iter().map(|p| p.count).max().unwrap_or(0);

    BanPerDateChartModel {
        title: "Ban count over time".to_string(),
        option: Some(BanPerDateChartOption {
            color: "#6767ec".to_string(),
            x_axis_name: "Date".to_string(),
            y_axis_name: "Bans".to_string(),
            series_name: "Bans".to_string(),
            y_min: min_ban_count.saturating_sub(1),
            y_max: max_ban_count + 1,
            mark_line_y: max_ban_count as f64 / 2.0,
            symbol_size: (6, 6),
            data_zoom_inside: true,
            points,
        }),
        empty_message: None,
    }
}

/// Converts an account-creation ISO date string to duration in years relative to `now`
/// (port of `formatDateToDurationYears` in `ui/ban/stats/ban-stats.tsx`).
pub fn format_date_to_duration_years(date_iso: &str, now: DateTime<Utc>) -> f64 {
    let Some(parsed) = parse_iso_datetime_utc(date_iso) else {
        return 0.0;
    };
    let duration_ms = (now - parsed).num_milliseconds() as f64;
    let ms_per_year = 1000.0 * 60.0 * 60.0 * 24.0 * 365.25;
    round_number(duration_ms / ms_per_year, Some(1))
}

/// Server payload returned by `FetchBanStats`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanStatsRaw {
    pub account_count: usize,
    pub banned_account_count: usize,
    pub banned_account_percentage: f64,
    pub banned_accounts: Vec<BannedSteamAccount>,
    pub average_banned_account_per_match: f64,
    pub average_banned_account_age_in_months: Option<String>,
    pub median_banned_account_age_in_months: Option<String>,
}

/// Normalized component state matching `State` in `ui/ban/stats/ban-stats.tsx`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanStatsState {
    pub account_count: usize,
    pub banned_account_count: usize,
    pub banned_account_percentage: f64,
    pub banned_accounts: Vec<BannedSteamAccount>,
    pub average_banned_account_per_match: f64,
    pub average_banned_account_age_in_years: f64,
    pub median_banned_account_age_in_years: f64,
}

impl BanStatsState {
    /// Converts raw `FetchBanStats` IPC data into `BanStatsState`.
    pub fn from_raw(raw: BanStatsRaw, now: DateTime<Utc>) -> Self {
        let average_banned_account_age_in_years = raw
            .average_banned_account_age_in_months
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|date| format_date_to_duration_years(date, now))
            .unwrap_or(0.0);
        let median_banned_account_age_in_years = raw
            .median_banned_account_age_in_months
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|date| format_date_to_duration_years(date, now))
            .unwrap_or(0.0);

        Self {
            account_count: raw.account_count,
            banned_account_count: raw.banned_account_count,
            banned_account_percentage: raw.banned_account_percentage,
            banned_accounts: raw.banned_accounts,
            average_banned_account_per_match: raw.average_banned_account_per_match,
            average_banned_account_age_in_years,
            median_banned_account_age_in_years,
        }
    }
}

/// Single KPI panel descriptor displayed at the top of `BanStats`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanStatCard {
    pub title: String,
    pub value: String,
}

/// Full view model mirroring `BanStats` render branches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum BanStatsViewModel {
    Loading {
        message: String,
    },
    Error {
        message: String,
    },
    NoStats(NoStatsModel),
    Ready {
        cards: Vec<BanStatCard>,
        last_bans: LastBansViewModel,
        competitive_rank_chart: BanPerCompetitiveRankChartModel,
        premier_rank_chart: BanPerPremierRankChartModel,
        date_chart: BanPerDateChartModel,
    },
}

/// Builds `BanStatsViewModel` from fetch status and normalized stats state.
pub fn build_ban_stats_view_model(status: Status, stats: &BanStatsState) -> BanStatsViewModel {
    match status {
        Status::Idle | Status::Loading => BanStatsViewModel::Loading {
            message: "Loading ban stats\u{2026}".to_string(),
        },
        Status::Error => BanStatsViewModel::Error {
            message: "An error occurred".to_string(),
        },
        Status::Success => {
            if stats.account_count == 0 {
                return BanStatsViewModel::NoStats(NoStatsModel::default());
            }

            let cards = vec![
                BanStatCard {
                    title: "Players".to_string(),
                    value: stats.account_count.to_string(),
                },
                BanStatCard {
                    title: "Banned players".to_string(),
                    value: stats.banned_account_count.to_string(),
                },
                BanStatCard {
                    title: "Banned players percentage".to_string(),
                    value: format!("{}%", stats.banned_account_percentage),
                },
                BanStatCard {
                    title: "AVG banned players/match".to_string(),
                    value: stats.average_banned_account_per_match.to_string(),
                },
                BanStatCard {
                    title: "AVG banned account age".to_string(),
                    value: pluralize_f64(
                        stats.average_banned_account_age_in_years,
                        "# year",
                        "# years",
                    ),
                },
                BanStatCard {
                    title: "Median banned account age".to_string(),
                    value: pluralize_f64(
                        stats.median_banned_account_age_in_years,
                        "# year",
                        "# years",
                    ),
                },
            ];

            BanStatsViewModel::Ready {
                cards,
                last_bans: build_last_bans_view_model(&stats.banned_accounts),
                competitive_rank_chart: build_ban_per_competitive_rank_chart(
                    &stats.banned_accounts,
                ),
                premier_rank_chart: build_ban_per_premier_rank_chart(&stats.banned_accounts),
                date_chart: build_ban_per_date_chart(&stats.banned_accounts),
            }
        }
    }
}
