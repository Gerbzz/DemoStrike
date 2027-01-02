// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/search-event.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SearchEvent {
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "five-kill")]
    FiveKill,
    #[serde(rename = "four-kill")]
    FourKill,
    #[serde(rename = "one-vs-five")]
    OneVsFive,
    #[serde(rename = "one-vs-four")]
    OneVsFour,
    #[serde(rename = "one-vs-three")]
    OneVsThree,
    #[serde(rename = "ninja-defuse")]
    NinjaDefuse,
    #[serde(rename = "round-start")]
    RoundStart,
}
