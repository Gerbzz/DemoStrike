// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/downloads-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/use-downloads-state.ts

//! Combined `DownloadsState` reducer and cross-provider filter/query selectors.

use serde::{Deserialize, Serialize};

use super::actions::DownloadsRootAction;
use super::faceit::{FaceitState, faceit_reducer};
use super::five_eplay::{FiveEPlayState, five_eplay_reducer};
use super::pending::{PendingDownloadsState, pending_downloads_reducer};
use super::renown::{RenownState, renown_reducer};
use super::types::{DownloadSource, DownloadStatus, DownloadsFilter};
use super::valve::{ValveState, valve_reducer};

/// Combined downloads reducer state matching `downloadsReducer` (`downloads-reducer.ts`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DownloadsState {
    pub valve: ValveState,
    pub faceit: FaceitState,
    pub renown: RenownState,
    #[serde(rename = "5eplay")]
    pub five_eplay: FiveEPlayState,
    pub pending: PendingDownloadsState,
}

/// Pure combined reducer matching `combineReducers({ valve, faceit, renown, '5eplay', pending })`.
pub fn downloads_reducer(state: DownloadsState, action: &DownloadsRootAction) -> DownloadsState {
    DownloadsState {
        valve: valve_reducer(state.valve, action),
        faceit: faceit_reducer(state.faceit, action),
        renown: renown_reducer(state.renown, action),
        five_eplay: five_eplay_reducer(state.five_eplay, action),
        pending: pending_downloads_reducer(state.pending, action),
    }
}

/// Root selector helper mirroring `useDownloadsState`.
pub fn select_downloads_state(state: &DownloadsState) -> &DownloadsState {
    state
}

/// Cross-provider match summary returned by filtered catalog queries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilteredMatchSummary {
    pub source: DownloadSource,
    pub match_id: String,
    pub map_name: String,
    pub date: String,
    pub duration_in_seconds: u32,
    pub download_status: DownloadStatus,
}

/// Filters matches across Valve, FACEIT, Renown, and 5EPlay slices.
pub fn filter_all_matches(
    state: &DownloadsState,
    filter: &DownloadsFilter,
) -> Vec<FilteredMatchSummary> {
    let mut results = Vec::new();

    for m in &state.valve.matches {
        if filter.matches(DownloadSource::Valve, m.download_status, &m.map_name) {
            results.push(FilteredMatchSummary {
                source: DownloadSource::Valve,
                match_id: m.id.clone(),
                map_name: m.map_name.clone(),
                date: m.date.clone(),
                duration_in_seconds: m.duration_in_seconds,
                download_status: m.download_status,
            });
        }
    }

    for m in &state.faceit.matches {
        if filter.matches(DownloadSource::Faceit, m.download_status, &m.map_name) {
            results.push(FilteredMatchSummary {
                source: DownloadSource::Faceit,
                match_id: m.id.clone(),
                map_name: m.map_name.clone(),
                date: m.date.clone(),
                duration_in_seconds: m.duration_in_seconds,
                download_status: m.download_status,
            });
        }
    }

    for m in &state.renown.matches {
        if filter.matches(DownloadSource::Renown, m.download_status, &m.map_name) {
            results.push(FilteredMatchSummary {
                source: DownloadSource::Renown,
                match_id: m.id.clone(),
                map_name: m.map_name.clone(),
                date: m.date.clone(),
                duration_in_seconds: m.duration_in_seconds,
                download_status: m.download_status,
            });
        }
    }

    for m in &state.five_eplay.matches {
        if filter.matches(DownloadSource::FiveEPlay, m.download_status, &m.map_name) {
            results.push(FilteredMatchSummary {
                source: DownloadSource::FiveEPlay,
                match_id: m.id.clone(),
                map_name: m.map_name.clone(),
                date: m.date.clone(),
                duration_in_seconds: m.duration_in_seconds,
                download_status: m.download_status,
            });
        }
    }

    results
}
