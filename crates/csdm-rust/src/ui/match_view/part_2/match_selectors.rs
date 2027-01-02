// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/use-unsafe-current-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/use-current-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/use-current-match-checksum.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/use-current-match-map.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/use-match-overview.ts

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::types::{MapInfo, MatchData};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MatchSelectorError {
    #[error("Current match not defined")]
    CurrentMatchNotDefined,
    #[error("useMatchOverview must be used within a MatchOverviewContext.Provider")]
    MissingMatchOverviewContext,
}

/// Redux slice shape mirroring `state.match.entity`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchEntityState {
    pub match_data: Option<MatchData>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/use-unsafe-current-match.ts
pub fn select_unsafe_current_match(state: &MatchEntityState) -> Option<&MatchData> {
    state.match_data.as_ref()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/use-current-match.ts
pub fn select_current_match(state: &MatchEntityState) -> Result<&MatchData, MatchSelectorError> {
    select_unsafe_current_match(state).ok_or(MatchSelectorError::CurrentMatchNotDefined)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/use-current-match-checksum.ts
pub fn select_current_match_checksum(state: &MatchEntityState) -> Result<&str, MatchSelectorError> {
    Ok(select_current_match(state)?.checksum.as_str())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/use-current-match-map.ts
pub fn select_current_match_map<'a>(
    state: &MatchEntityState,
    maps: &'a [MapInfo],
) -> Result<Option<&'a MapInfo>, MatchSelectorError> {
    let current = select_current_match(state)?;
    Ok(maps
        .iter()
        .find(|map| map.name == current.map_name && map.game == current.game))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/use-match-overview.ts
/// Generic overview context holding the Team A and Team B scoreboard tables.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MatchOverviewContext<T> {
    pub table_team_a: Option<T>,
    pub table_team_b: Option<T>,
}

pub fn select_match_overview<'a, T>(
    ctx: &'a MatchOverviewContext<T>,
) -> Result<(&'a T, &'a T), MatchSelectorError> {
    match (&ctx.table_team_a, &ctx.table_team_b) {
        (Some(team_a), Some(team_b)) => Ok((team_a, team_b)),
        _ => Err(MatchSelectorError::MissingMatchOverviewContext),
    }
}
