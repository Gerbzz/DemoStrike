// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/argument.ts
use serde::{Deserialize, Serialize};

use super::external_types::ArgumentName;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Argument {
    pub name: ArgumentName,
    pub value: String,
}
