// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/tasks/download-last-matches-if-necessary.ts

use super::super::types::{Download, ServerError, ServerSettings};

/// Backend operations invoked by `download_last_matches_if_necessary`.
pub trait StartupDownloadBackend: Send + Sync {
    fn get_settings(&self) -> Result<ServerSettings, ServerError>;
    fn delete_old_download_histories(&self) -> Result<(), ServerError>;
    fn is_counter_strike_running(&self) -> Result<bool, ServerError>;
    fn download_last_valve_matches(&self) -> Result<Vec<Download>, ServerError>;
    fn download_last_faceit_matches(&self) -> Result<Vec<Download>, ServerError>;
    fn download_last_renown_matches(&self) -> Result<Vec<Download>, ServerError>;
    fn download_last_5eplay_matches(&self) -> Result<Vec<Download>, ServerError>;
}

/// Summary of startup auto-downloads triggered across all configured platforms.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StartupDownloadSummary {
    pub valve: Vec<Download>,
    pub faceit: Vec<Download>,
    pub renown: Vec<Download>,
    pub five_e_play: Vec<Download>,
}

/// Mirrors `downloadLastMatchesIfNecessary()` in `download-last-matches-if-necessary.ts`.
pub fn download_last_matches_if_necessary(
    backend: &dyn StartupDownloadBackend,
) -> Result<StartupDownloadSummary, ServerError> {
    let settings = backend.get_settings()?;
    backend.delete_old_download_histories()?;

    let mut summary = StartupDownloadSummary::default();

    if settings.download.download_valve_demos_at_startup && !backend.is_counter_strike_running()? {
        summary.valve = backend.download_last_valve_matches()?;
    }

    if settings.download.download_faceit_demos_at_startup {
        summary.faceit = backend.download_last_faceit_matches()?;
    }

    if settings.download.download_renown_demos_at_startup {
        summary.renown = backend.download_last_renown_matches()?;
    }

    if settings.download.download_5eplay_demos_at_startup {
        summary.five_e_play = backend.download_last_5eplay_matches()?;
    }

    Ok(summary)
}
