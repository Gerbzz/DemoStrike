// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/tasks/download-last-valve-matches.ts

use super::super::download_queue::{DownloadBackend, DownloadDemoQueue};
use super::super::get_error_code_from_error::get_error_code_from_error;
use super::super::messages::{Message, ServerPushMessageName};
use super::super::server::WebSocketServer;
use super::super::types::{Download, DownloadStatus, ServerError, ValveMatchRecord};

/// Backend operations for fetching recent Valve matchmaking games and download history.
pub trait ValveMatchesBackend: Send + Sync {
    fn fetch_last_valve_matches(
        &self,
        on_steam_id_detected: &mut dyn FnMut(&str),
    ) -> Result<Vec<ValveMatchRecord>, ServerError>;
    fn fetch_download_history_match_ids(&self) -> Result<Vec<String>, ServerError>;
}

/// Fetches recent Valve matches, filters out already-downloaded or historical matches,
/// enqueues the remaining ones into `download_queue`, and emits all push progress messages.
pub fn download_last_valve_matches(
    server: &WebSocketServer,
    download_queue: &mut DownloadDemoQueue,
    download_backend: &dyn DownloadBackend,
    valve_backend: &dyn ValveMatchesBackend,
) -> Vec<Download> {
    server.send_push_message(&Message::without_payload(
        ServerPushMessageName::FetchLastValveMatchesStart,
    ));

    let result = (|| -> Result<Vec<Download>, ServerError> {
        let mut on_steam_id_detected = |steam_id: &str| {
            if let Ok(msg) = Message::from_typed(
                ServerPushMessageName::FetchLastValveMatchesSteamIdDetected,
                &steam_id,
            ) {
                server.send_push_message(&msg);
            }
        };

        let last_matches = valve_backend.fetch_last_valve_matches(&mut on_steam_id_detected)?;
        let downloaded_match_ids = valve_backend.fetch_download_history_match_ids()?;

        let downloads: Vec<Download> = last_matches
            .iter()
            .filter(|m| {
                m.download_status == DownloadStatus::NotDownloaded
                    && !downloaded_match_ids.iter().any(|id| id == &m.id)
            })
            .map(Download::from_valve_match)
            .collect();

        let downloads_added =
            download_queue.add_downloads(downloads, server, download_backend)?;

        if let Ok(msg) = Message::from_typed(
            ServerPushMessageName::FetchLastValveMatchesSuccess,
            &last_matches,
        ) {
            server.send_push_message(&msg);
        }

        Ok(downloads_added)
    })();

    match result {
        Ok(added) => added,
        Err(error) => {
            let error_code = get_error_code_from_error(&error);
            if let Ok(msg) = Message::from_typed(
                ServerPushMessageName::FetchLastValveMatchesError,
                &error_code,
            ) {
                server.send_push_message(&msg);
            }
            Vec::new()
        }
    }
}
