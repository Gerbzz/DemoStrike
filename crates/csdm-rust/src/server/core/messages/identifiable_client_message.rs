// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/identifiable-client-message.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// WebSocket message tagged with a unique correlation `uuid` for request/reply routing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IdentifiableClientMessage<MessageName = String, Payload = Value> {
    pub name: MessageName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Payload>,
    pub uuid: String,
}

impl<MessageName, Payload> IdentifiableClientMessage<MessageName, Payload> {
    pub fn new(name: MessageName, payload: Option<Payload>, uuid: impl Into<String>) -> Self {
        Self {
            name,
            payload,
            uuid: uuid.into(),
        }
    }

    pub fn with_payload(name: MessageName, payload: Payload, uuid: impl Into<String>) -> Self {
        Self {
            name,
            payload: Some(payload),
            uuid: uuid.into(),
        }
    }

    pub fn without_payload(name: MessageName, uuid: impl Into<String>) -> Self {
        Self {
            name,
            payload: None,
            uuid: uuid.into(),
        }
    }
}
