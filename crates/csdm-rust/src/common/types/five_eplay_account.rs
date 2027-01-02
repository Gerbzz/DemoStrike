// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/5eplay-account.ts
use serde::{Deserialize, Serialize};

use super::third_party_account::ThirdPartyAccount;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayAccount {
    #[serde(flatten)]
    pub account: ThirdPartyAccount,
    pub domain_id: String,
}
