// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/listeners/on-get-screen-size.ts

//! WebSocket listener for `get-screen-size` returning the primary display's dimensions.

use crate::desktop::types::Size;

/// Return the primary display's screen dimensions.
pub const fn on_get_screen_size(primary_display_size: Size) -> Size {
    primary_display_size
}
