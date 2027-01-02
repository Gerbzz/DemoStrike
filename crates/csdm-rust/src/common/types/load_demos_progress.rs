// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/load-demos-progress.ts
use serde::{Deserialize, Serialize};

/// Steps reported while loading the demos table.
/// Archives are extracted first so their demos can be discovered, then the demos are loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LoadDemosStep {
    #[serde(rename = "scanning-archives")]
    ScanningArchives,
    #[serde(rename = "extracting-archives")]
    ExtractingArchives,
    #[serde(rename = "loading-demos")]
    LoadingDemos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadDemosProgress {
    pub step: LoadDemosStep,
    pub current: u32,
    pub total: u32,
}
