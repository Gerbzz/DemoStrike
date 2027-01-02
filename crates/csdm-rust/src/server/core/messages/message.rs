// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/message.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A WebSocket message envelope.
///
/// Mirrors the TypeScript conditional type `Message<MessageName, Payload>`:
/// the `payload` JSON field is omitted completely when `payload` is `None`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message<MessageName, Payload = Value> {
    pub name: MessageName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Payload>,
}

impl<MessageName, Payload> Message<MessageName, Payload> {
    pub fn new(name: MessageName, payload: Payload) -> Self {
        Self {
            name,
            payload: Some(payload),
        }
    }

    pub fn without_payload(name: MessageName) -> Self {
        Self {
            name,
            payload: None,
        }
    }

    pub fn with_optional_payload(name: MessageName, payload: Option<Payload>) -> Self {
        Self { name, payload }
    }
}

impl<MessageName> Message<MessageName, Value> {
    /// Converts a strongly-typed payload into a JSON `Value` message envelope.
    pub fn from_typed<T: Serialize>(name: MessageName, payload: &T) -> Result<Self, serde_json::Error> {
        Ok(Self {
            name,
            payload: Some(serde_json::to_value(payload)?),
        })
    }
}

/// Alias matching `SendableMessage<Handlers, MessageName>` in TypeScript.
pub type SendableMessage<MessageName, Payload = Value> = Message<MessageName, Payload>;
