// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/create-web-socket-client.ts

//! Factory wiring all 7 main-process WebSocket server message listeners onto a [`WebSocketClient`].

use crate::desktop::electron_main::web_socket::web_socket_client::{
    MainWsListenerKind, WebSocketClient,
};
use crate::desktop::types::MainServerMessageName;

/// Construct a [`WebSocketClient`] with all canonical main-process listeners registered.
pub fn create_web_socket_client(port: u16) -> WebSocketClient {
    let mut client = WebSocketClient::new(port);
    client.on(
        MainServerMessageName::NewBannedAccounts,
        MainWsListenerKind::OnNewBannedAccounts,
    );
    client.on(
        MainServerMessageName::NewBannedAccountsError,
        MainWsListenerKind::OnCheckForNewBannedAccountsError,
    );
    client.on(
        MainServerMessageName::DownloadValveDemoStarted,
        MainWsListenerKind::OnDownloadValveDemoStarted,
    );
    client.on(
        MainServerMessageName::DownloadFaceitDemoStarted,
        MainWsListenerKind::OnDownloadFaceitDemoStarted,
    );
    client.on(
        MainServerMessageName::Download5EPlayDemoStarted,
        MainWsListenerKind::OnDownload5EplayDemoStarted,
    );
    client.on(
        MainServerMessageName::DownloadRenownDemosStarted,
        MainWsListenerKind::OnDownloadRenownDemosStarted,
    );
    client.on(
        MainServerMessageName::GetScreenSize,
        MainWsListenerKind::OnGetScreenSize,
    );
    client
}
