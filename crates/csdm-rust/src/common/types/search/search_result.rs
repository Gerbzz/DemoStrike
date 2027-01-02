// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/search-result.ts
use serde::{Deserialize, Serialize};

use super::clutch_result::ClutchResult;
use super::kill_result::KillResult;
use super::multi_kill_result::MultiKillResult;
use super::ninja_defuse_result::NinjaDefuseResult;
use super::round_result::RoundResult;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchResult {
    MultiKills(Vec<MultiKillResult>),
    Clutches(Vec<ClutchResult>),
    NinjaDefuses(Vec<NinjaDefuseResult>),
    Rounds(Vec<RoundResult>),
    Kills(Vec<KillResult>),
}
