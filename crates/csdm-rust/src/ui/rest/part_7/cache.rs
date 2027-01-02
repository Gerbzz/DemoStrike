//! Ports of `ui/cache/*`.
//!
//! Covers:
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/cache/cache-reducer.ts`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/cache/use-cache.ts`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/cache/use-match-checksums.ts`

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cache/cache-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cache/use-cache.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cache/use-match-checksums.ts

use serde::{Deserialize, Serialize};

/// Redux cache slice matching `ui/cache/cache-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CacheState {
    pub match_checksums: Vec<String>,
}

/// Initial state matching `cache-reducer.ts`.
pub fn initial_cache_state() -> CacheState {
    CacheState {
        match_checksums: Vec::new(),
    }
}

/// Actions handled by `cacheReducer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum CacheAction {
    #[serde(rename = "bootstrap/initializeAppSuccess")]
    InitializeAppSuccess { match_checksums: Vec<String> },
    #[serde(rename = "demos/fetchSuccess")]
    FetchDemosSuccess { match_checksums: Vec<String> },
    #[serde(rename = "analyses/insertMatchSuccess")]
    InsertMatchSuccess { checksum: String },
    #[serde(rename = "matches/deleteSuccess")]
    DeleteMatchesSuccess { deleted_checksums: Vec<String> },
}

/// Pure reducer port of `cacheReducer` in `ui/cache/cache-reducer.ts`.
///
/// Refreshing demos also refreshes `match_checksums` so demos analyzed outside
/// the application (e.g., via CLI) are reported as analyzed.
pub fn cache_reducer(mut state: CacheState, action: CacheAction) -> CacheState {
    match action {
        CacheAction::InitializeAppSuccess { match_checksums }
        | CacheAction::FetchDemosSuccess { match_checksums } => {
            state.match_checksums = match_checksums;
        }
        CacheAction::InsertMatchSuccess { checksum } => {
            if !state.match_checksums.contains(&checksum) {
                state.match_checksums.push(checksum);
            }
        }
        CacheAction::DeleteMatchesSuccess { deleted_checksums } => {
            state
                .match_checksums
                .retain(|checksum| !deleted_checksums.contains(checksum));
        }
    }

    state
}

/// Pure selector port of `useCache` in `ui/cache/use-cache.ts`.
pub fn use_cache(state: &CacheState) -> &CacheState {
    state
}

/// Pure selector port of `useMatchChecksums` in `ui/cache/use-match-checksums.ts`.
pub fn use_match_checksums(cache: &CacheState) -> &[String] {
    &cache.match_checksums
}

/// Convenience check whether a demo checksum is already cached as analyzed.
pub fn has_match_checksum(cache: &CacheState, checksum: &str) -> bool {
    cache.match_checksums.iter().any(|c| c == checksum)
}
