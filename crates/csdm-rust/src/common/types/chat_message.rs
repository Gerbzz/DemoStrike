// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/chat-message.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;
use super::counter_strike::TeamNumber;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub message: String,
    pub sender_is_alive: bool,
    pub sender_side: TeamNumber,
    pub sender_steam_id: String,
    pub sender_name: String,
}
