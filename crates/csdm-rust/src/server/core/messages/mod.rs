//! Ported WebSocket server message protocol types, name enums, and handler registry.

pub mod cli_client_message_name;
pub mod game_client_message_name;
pub mod game_server_message_name;
pub mod handler;
pub mod identifiable_client_message;
pub mod main_client_message_name;
pub mod main_server_message_name;
pub mod message;
pub mod renderer_client_message_name;
pub mod server_push_message_name;
pub mod shared_server_message_name;

pub use cli_client_message_name::CliClientMessageName;
pub use game_client_message_name::{
    FocusedPlayer, GameClientMessageName, GameClientMessagePayload, GameVideoSequencePayload,
};
pub use game_server_message_name::{GameServerMessageName, GameServerMessagePayload};
pub use handler::{HandlerContext, HandlerError, HandlerFn, HandlerRegistry, HandlerResult};
pub use identifiable_client_message::IdentifiableClientMessage;
pub use main_client_message_name::MainClientMessageName;
pub use main_server_message_name::{
    MainServerMessageName, MainServerMessagePayload, MainServerMessageResponse,
};
pub use message::{Message, SendableMessage};
pub use renderer_client_message_name::RendererClientMessageName;
pub use server_push_message_name::{
    ServerPushListener, ServerPushMessageName, ServerPushMessagePayload,
};
pub use shared_server_message_name::{
    ReplyErrorPayload, SharedServerMessageName, SharedServerMessagePayload,
};
