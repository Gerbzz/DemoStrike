// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/handler.ts

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;

use super::shared_server_message_name::ReplyErrorPayload;
use super::super::types::{ErrorCode, ServerError};

/// Context passed to a WebSocket message handler.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HandlerContext {
    /// Unique id of the client socket connection that sent the message. It allows tracking
    /// resources owned by a connection so they can be released when it disconnects.
    /// Only CLI connections provide it today.
    pub client_id: Option<String>,
}

impl HandlerContext {
    pub fn with_client_id(client_id: impl Into<String>) -> Self {
        Self {
            client_id: Some(client_id.into()),
        }
    }
}

/// Error returned by a message handler. Mirrors the TS router's behavior of propagating
/// numeric `ErrorCode`, string messages, or falling back to `ErrorCode::UnknownError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandlerError {
    Code(ErrorCode),
    Message(String),
    Unknown(String),
}

impl HandlerError {
    pub fn to_reply_payload(&self) -> ReplyErrorPayload {
        match self {
            Self::Code(code) => ReplyErrorPayload::Code(*code),
            Self::Message(msg) => ReplyErrorPayload::Message(msg.clone()),
            Self::Unknown(_) => ReplyErrorPayload::Code(ErrorCode::UnknownError),
        }
    }

    pub fn should_log_error(&self) -> bool {
        match self {
            Self::Code(code) => *code == ErrorCode::UnknownError,
            Self::Message(_) | Self::Unknown(_) => true,
        }
    }
}

impl From<ErrorCode> for HandlerError {
    fn from(code: ErrorCode) -> Self {
        Self::Code(code)
    }
}

impl From<ServerError> for HandlerError {
    fn from(err: ServerError) -> Self {
        let code = err.error_code();
        if code == ErrorCode::UnknownError {
            Self::Unknown(err.to_string())
        } else {
            Self::Code(code)
        }
    }
}

impl From<String> for HandlerError {
    fn from(msg: String) -> Self {
        Self::Message(msg)
    }
}

impl From<&str> for HandlerError {
    fn from(msg: &str) -> Self {
        Self::Message(msg.to_owned())
    }
}

pub type HandlerResult = Result<Value, HandlerError>;

/// Dynamic handler closure accepting an optional JSON payload and optional `HandlerContext`.
pub type HandlerFn = Arc<dyn Fn(Option<Value>, Option<&HandlerContext>) -> HandlerResult + Send + Sync>;

/// Registry mapping wire message names to their handlers.
#[derive(Default, Clone)]
pub struct HandlerRegistry {
    handlers: HashMap<String, HandlerFn>,
}

impl HandlerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<F>(&mut self, name: impl Into<String>, handler: F)
    where
        F: Fn(Option<Value>, Option<&HandlerContext>) -> HandlerResult + Send + Sync + 'static,
    {
        self.handlers.insert(name.into(), Arc::new(handler));
    }

    /// Registers a handler that deserializes a typed payload and serializes a typed response.
    pub fn register_typed<P, R, F>(&mut self, name: impl Into<String>, handler: F)
    where
        P: serde::de::DeserializeOwned + 'static,
        R: serde::Serialize + 'static,
        F: Fn(P, Option<&HandlerContext>) -> Result<R, HandlerError> + Send + Sync + 'static,
    {
        self.register(name, move |payload, ctx| {
            let value = payload.unwrap_or(Value::Null);
            let typed_payload: P = serde_json::from_value(value)
                .map_err(|err| HandlerError::Message(format!("invalid payload: {err}")))?;
            let result = handler(typed_payload, ctx)?;
            serde_json::to_value(result)
                .map_err(|err| HandlerError::Unknown(format!("failed to serialize reply: {err}")))
        });
    }

    /// Registers a handler that accepts no payload (`void`).
    pub fn register_no_payload<R, F>(&mut self, name: impl Into<String>, handler: F)
    where
        R: serde::Serialize + 'static,
        F: Fn(Option<&HandlerContext>) -> Result<R, HandlerError> + Send + Sync + 'static,
    {
        self.register(name, move |_payload, ctx| {
            let result = handler(ctx)?;
            serde_json::to_value(result)
                .map_err(|err| HandlerError::Unknown(format!("failed to serialize reply: {err}")))
        });
    }

    pub fn unregister(&mut self, name: &str) -> bool {
        self.handlers.remove(name).is_some()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.handlers.contains_key(name)
    }

    pub fn get(&self, name: &str) -> Option<&HandlerFn> {
        self.handlers.get(name)
    }

    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }

    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.handlers.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }

    /// Dispatches a message by name. Returns `None` if no handler is registered for `name`.
    pub fn dispatch(
        &self,
        name: &str,
        payload: Option<Value>,
        context: Option<&HandlerContext>,
    ) -> Option<HandlerResult> {
        let handler = self.handlers.get(name)?;
        Some(handler(payload, context))
    }
}
