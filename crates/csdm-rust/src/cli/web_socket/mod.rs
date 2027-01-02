//! Ported WebSocket CLI client from `src/cli/web-socket/`.

pub mod cli_web_socket_client;

pub use cli_web_socket_client::{
    CliRequest, CliWebSocketClient, CliWebSocketTransport, InMemoryTransport, PushListenerId,
    SendOptions, ServerEnvelope, DEFAULT_REQUEST_TIMEOUT_MS,
};
