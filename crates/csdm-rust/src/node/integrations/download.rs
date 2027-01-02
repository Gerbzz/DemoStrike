// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/assert-download-folder-is-valid.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/build-download-from-share-code.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/errors/decode-sharecode-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/errors/download-folder-not-defined.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/errors/download-folder-not-exists.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/errors/download-link-expired.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/errors/invalid-share-code.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/errors/match-already-downloaded.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/errors/match-already-in-download-queue.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/errors/write-info-file-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/get-archive-format-from-demo-url.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/get-archive-format-from-demo-url.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/get-download-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/download/is-download-link-expired.ts

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use super::errors::{AbortSignal, ErrorCode};
use super::faceit::FaceitMatch;
use super::five_eplay::FiveEPlayMatch;
use super::renown::RenownMatch;
use super::types::{ArchiveFormat, DownloadSource, DownloadStatus, Game, TeamNumber};

/// Temporary file suffix used during streaming download before atomic rename to `.dem`.
pub const PARTIAL_DOWNLOAD_EXTENSION: &str = ".csdm-partial";

/// Base-57 dictionary used by Counter-Strike match share codes (`csgo-sharecode`).
const SHARE_CODE_DICTIONARY: &[u8] = b"ABCDEFGHJKLMNOPQRSTUVWXYZabcdefhijkmnopqrstuvwxyz23456789";

/// All errors ported from `node/download/errors/*.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DownloadError {
    #[error("Error decoding share code {0}")]
    DecodeShareCodeError(String),

    #[error("Download folder not defined")]
    DownloadFolderNotDefined,

    #[error("Download folder doesn't exist")]
    DownloadFolderNotExists,

    #[error("Download link expired")]
    DownloadLinkExpired,

    #[error("Invalid share code {0}")]
    InvalidShareCode(String),

    #[error("Match already downloaded")]
    MatchAlreadyDownloaded,

    #[error("Match already in download queue")]
    MatchAlreadyInDownloadQueue,

    #[error("Error while writing demo info file.")]
    WriteDemoInfoFileError,

    #[error("No matches found")]
    NoMatchesFound,
}

impl DownloadError {
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::DecodeShareCodeError(_) => ErrorCode::DecodeShareCodeError,
            Self::DownloadFolderNotDefined => ErrorCode::DownloadFolderNotDefined,
            Self::DownloadFolderNotExists => ErrorCode::DownloadFolderNotExists,
            Self::DownloadLinkExpired => ErrorCode::DemoLinkExpired,
            Self::InvalidShareCode(_) => ErrorCode::InvalidShareCode,
            Self::MatchAlreadyDownloaded => ErrorCode::MatchAlreadyDownloaded,
            Self::MatchAlreadyInDownloadQueue => ErrorCode::MatchAlreadyInDownloadQueue,
            Self::WriteDemoInfoFileError => ErrorCode::WriteDemoInfoFileError,
            Self::NoMatchesFound => ErrorCode::BoilerNoMatchesFound,
        }
    }
}

/// Validates that a configured download folder exists (`node/download/assert-download-folder-is-valid.ts`).
pub fn assert_download_folder_is_valid(download_folder_path: Option<&Path>) -> Result<&Path, DownloadError> {
    let Some(folder) = download_folder_path else {
        return Err(DownloadError::DownloadFolderNotDefined);
    };
    if !folder.exists() {
        return Err(DownloadError::DownloadFolderNotExists);
    }
    Ok(folder)
}

/// Extracts the URL pathname without scheme/authority/query/fragment, mirroring `URL.parse(demoUrl)?.pathname ?? demoUrl`.
fn extract_url_pathname(demo_url: &str) -> &str {
    // Strip fragment first, then query string.
    let without_fragment = demo_url.split('#').next().unwrap_or(demo_url);
    let without_query = without_fragment.split('?').next().unwrap_or(without_fragment);

    if let Some(scheme_pos) = without_query.find("://") {
        let after_scheme = &without_query[scheme_pos + 3..];
        match after_scheme.find('/') {
            Some(slash_idx) => &after_scheme[slash_idx..],
            None => "/",
        }
    } else {
        without_query
    }
}

/// Ported from `getArchiveFormatFromDemoUrl` (`node/download/get-archive-format-from-demo-url.ts`).
/// Returns the archive format detected from the URL's pathname (ignoring query parameters and fragments).
pub fn get_archive_format_from_demo_url(demo_url: &str) -> Option<ArchiveFormat> {
    let pathname = extract_url_pathname(demo_url).to_ascii_lowercase();
    ArchiveFormat::ALL
        .iter()
        .copied()
        .find(|format| pathname.ends_with(&format!(".{}", format.as_str())))
}

/// Evaluates whether a demo download link is expired based on URL emptiness and HTTP HEAD status
/// (`node/download/is-download-link-expired.ts`).
pub fn is_download_link_expired_from_status(demo_url: &str, head_http_status: Option<u16>) -> bool {
    if demo_url.is_empty() {
        return true;
    }
    head_http_status != Some(200)
}

/// Abstraction for probing remote demo link availability via HTTP `HEAD`.
pub trait DownloadLinkProber {
    /// Performs a `HEAD` request to `demo_url` and returns `Some(status_code)` or `None` on network error.
    fn head_status(&self, demo_url: &str) -> Option<u16>;
}

/// Returns whether a download link is expired using a `DownloadLinkProber`.
pub fn is_download_link_expired(demo_url: &str, prober: &dyn DownloadLinkProber) -> bool {
    if demo_url.is_empty() {
        return true;
    }
    is_download_link_expired_from_status(demo_url, prober.head_status(demo_url))
}

/// Ported from `getDownloadStatus` (`node/download/get-download-status.ts`).
pub fn get_download_status(
    download_folder_path: Option<&Path>,
    match_id: &str,
    demo_url: &str,
    prober: &dyn DownloadLinkProber,
) -> DownloadStatus {
    if let Some(folder) = download_folder_path {
        let demo_path = build_demo_path(folder, match_id);
        if demo_path.exists() {
            return DownloadStatus::Downloaded;
        }
    }

    if is_download_link_expired(demo_url, prober) {
        return DownloadStatus::Expired;
    }

    DownloadStatus::NotDownloaded
}

/// Builds `<downloadFolderPath>/<fileName>.dem`.
pub fn build_demo_path(download_folder_path: &Path, file_name: &str) -> PathBuf {
    download_folder_path.join(format!("{file_name}.dem"))
}

/// Builds `<demoPath>.info`.
pub fn build_demo_info_file_path(demo_path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.info", demo_path.display()))
}

/// Builds `<demoPath>.csdm-partial`.
pub fn build_partial_demo_path(demo_path: &Path) -> PathBuf {
    PathBuf::from(format!("{}{PARTIAL_DOWNLOAD_EXTENSION}", demo_path.display()))
}

/// Decoded CS:GO / CS2 match share code fields (`build-download-from-share-code.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareCodeMatchInfo {
    pub match_id: u64,
    pub reservation_id: u64,
    pub tv_port: u16,
}

impl ShareCodeMatchInfo {
    /// Arguments passed to the `boiler` executable: `[matchId, reservationId, tvPort]`.
    pub fn to_boiler_args(&self) -> [String; 3] {
        [
            self.match_id.to_string(),
            self.reservation_id.to_string(),
            self.tv_port.to_string(),
        ]
    }
}

/// Pure-Rust decoder for Counter-Strike share codes (`CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx`).
pub fn decode_match_share_code(share_code: &str) -> Result<ShareCodeMatchInfo, DownloadError> {
    let trimmed = share_code.trim();
    let stripped = trimmed
        .strip_prefix("CSGO-")
        .or_else(|| trimmed.strip_prefix("steam://rungame/730/76561202255233023/+csgo_download_match%20CSGO-"))
        .unwrap_or(trimmed);

    let clean: Vec<u8> = stripped.bytes().filter(|&b| b != b'-').collect();
    if clean.len() != 25 {
        return Err(DownloadError::InvalidShareCode(share_code.to_string()));
    }

    // Decode reversed base-57 digits into a 144-bit little-endian byte buffer (18 bytes).
    let mut big_bytes = [0u8; 18];
    for &ch in clean.iter().rev() {
        let Some(digit) = SHARE_CODE_DICTIONARY.iter().position(|&d| d == ch) else {
            return Err(DownloadError::InvalidShareCode(share_code.to_string()));
        };
        let mut carry = digit as u32;
        for byte in &mut big_bytes {
            let val = (*byte as u32) * 57 + carry;
            *byte = (val & 0xFF) as u8;
            carry = val >> 8;
        }
        if carry != 0 {
            return Err(DownloadError::DecodeShareCodeError(share_code.to_string()));
        }
    }

    // Big-endian layout in Valve's 18-byte sharecode payload:
    // bytes 17..=10 -> match_id (little-endian inside Valve's reversed byte order)
    // In standard CSGO sharecode bit-packing (big-endian big_int -> bytes[0..18]):
    // big_bytes is little-endian; reverse to big-endian first.
    big_bytes.reverse();
    let match_id = u64::from_le_bytes(big_bytes[0..8].try_into().expect("8 bytes"));
    let reservation_id = u64::from_le_bytes(big_bytes[8..16].try_into().expect("8 bytes"));
    let tv_port = u16::from_le_bytes(big_bytes[16..18].try_into().expect("2 bytes"));

    Ok(ShareCodeMatchInfo {
        match_id,
        reservation_id,
        tv_port,
    })
}

/// Valve match result (`common/types/valve-match.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ValveMatchResult {
    Tied = 0,
    TWon = 1,
    CTWon = 2,
}

/// Per-round player stats in a Valve match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayerRound {
    pub number: u32,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub headshot_count: u32,
    pub mvp_count: u32,
    pub has_won: bool,
    pub team_number: TeamNumber,
}

/// Player summary in a Valve match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayer {
    pub start_match_team_number: TeamNumber,
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub score: i32,
    pub mvp: u32,
    pub headshot_count: u32,
    pub rounds: Vec<ValvePlayerRound>,
}

/// Valve matchmaking match payload (`common/types/valve-match.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveMatch {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub demo_checksum: Option<String>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub duration_in_seconds: u64,
    pub score_team_started_ct: u32,
    pub score_team_started_t: u32,
    pub result: ValveMatchResult,
    pub team_name_started_ct: String,
    pub team_name_started_t: String,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub players: Vec<ValvePlayer>,
    pub demo_url: String,
    pub sharecode: String,
    pub download_status: DownloadStatus,
    #[serde(default)]
    pub protobuf_bytes: Vec<u8>,
}

/// Download progress payload (`common/download/download-types.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDemoProgressPayload {
    pub match_id: String,
    pub progress: f64,
}

/// Valve demo download descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveDownload {
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: ValveMatch,
}

/// FACEIT demo download descriptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitDownload {
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: FaceitMatch,
}

/// 5EPlay demo download descriptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayDownload {
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: FiveEPlayMatch,
}

/// Renown demo download descriptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownDownload {
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: RenownMatch,
}

/// Tagged union of all supported demo downloads (`common/download/download-types.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "source")]
pub enum Download {
    #[serde(rename = "valve")]
    Valve(ValveDownload),
    #[serde(rename = "faceit")]
    Faceit(FaceitDownload),
    #[serde(rename = "5eplay")]
    FiveEPlay(FiveEPlayDownload),
    #[serde(rename = "renown")]
    Renown(RenownDownload),
}

impl Download {
    pub fn match_id(&self) -> &str {
        match self {
            Self::Valve(d) => &d.match_id,
            Self::Faceit(d) => &d.match_id,
            Self::FiveEPlay(d) => &d.match_id,
            Self::Renown(d) => &d.match_id,
        }
    }

    pub fn file_name(&self) -> &str {
        match self {
            Self::Valve(d) => &d.file_name,
            Self::Faceit(d) => &d.file_name,
            Self::FiveEPlay(d) => &d.file_name,
            Self::Renown(d) => &d.file_name,
        }
    }

    pub fn demo_url(&self) -> &str {
        match self {
            Self::Valve(d) => &d.demo_url,
            Self::Faceit(d) => &d.demo_url,
            Self::FiveEPlay(d) => &d.demo_url,
            Self::Renown(d) => &d.demo_url,
        }
    }

    pub const fn source(&self) -> DownloadSource {
        match self {
            Self::Valve(_) => DownloadSource::Valve,
            Self::Faceit(_) => DownloadSource::Faceit,
            Self::FiveEPlay(_) => DownloadSource::FiveEPlay,
            Self::Renown(_) => DownloadSource::Renown,
        }
    }
}

/// Completion event payload (`DownloadDemoSuccess`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDemoSuccess {
    pub download: Download,
    pub demo_checksum: String,
}

/// Builds a `Download::Valve` entry from a resolved `ValveMatch` (`build-download-from-valve-match.ts`).
pub fn build_download_from_valve_match(match_data: ValveMatch) -> Download {
    Download::Valve(ValveDownload {
        game: match_data.game,
        match_id: match_data.id.clone(),
        file_name: match_data.name.clone(),
        demo_url: match_data.demo_url.clone(),
        match_data,
    })
}

/// Validates share code, folder, boiler response, and link expiration to construct a `Download`
/// (`node/download/build-download-from-share-code.ts`).
pub fn build_download_from_share_code<F>(
    share_code: &str,
    download_folder_path: Option<&Path>,
    fetch_match_by_share_info: F,
    prober: &dyn DownloadLinkProber,
) -> Result<Download, DownloadError>
where
    F: FnOnce(ShareCodeMatchInfo) -> Result<Option<ValveMatch>, DownloadError>,
{
    assert_download_folder_is_valid(download_folder_path)?;
    let info = decode_match_share_code(share_code)?;
    let Some(valve_match) = fetch_match_by_share_info(info)? else {
        return Err(DownloadError::NoMatchesFound);
    };
    if is_download_link_expired(&valve_match.demo_url, prober) {
        return Err(DownloadError::DownloadLinkExpired);
    }
    Ok(build_download_from_valve_match(valve_match))
}

/// Progress tracker for an active demo download, emitting updates every >= 1% or at 100%.
#[derive(Debug, Clone)]
pub struct DownloadTracker {
    pub match_id: String,
    pub received_bytes: u64,
    pub total_bytes: u64,
    last_reported_progress: f64,
    pub abort_signal: AbortSignal,
}

impl DownloadTracker {
    pub fn new(match_id: impl Into<String>, total_bytes: u64) -> Self {
        Self {
            match_id: match_id.into(),
            received_bytes: 0,
            total_bytes: total_bytes.max(1),
            last_reported_progress: 0.0,
            abort_signal: AbortSignal::new(),
        }
    }

    /// Records incoming bytes and returns a throttled progress payload whenever progress advances >= 1% or finishes.
    pub fn record_chunk(&mut self, chunk_len: u64) -> Option<DownloadDemoProgressPayload> {
        self.received_bytes = self.received_bytes.saturating_add(chunk_len);
        let progress = (self.received_bytes as f64 / self.total_bytes as f64).min(1.0);
        if progress - self.last_reported_progress >= 0.01 || (progress - 1.0).abs() < f64::EPSILON {
            self.last_reported_progress = progress;
            Some(DownloadDemoProgressPayload {
                match_id: self.match_id.clone(),
                progress,
            })
        } else {
            None
        }
    }
}

/// Pure-Rust stateful model of the sequential demo download queue (`server/download-queue.ts`).
#[derive(Debug, Default)]
pub struct DownloadQueue {
    pending: VecDeque<Download>,
    current: Option<Download>,
    trackers: HashMap<String, DownloadTracker>,
}

impl DownloadQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn has_downloads(&self) -> bool {
        self.current.is_some() || !self.pending.is_empty()
    }

    pub fn is_match_already_in_queue(&self, match_id: &str) -> bool {
        self.current
            .as_ref()
            .is_some_and(|d| d.match_id() == match_id)
            || self.pending.iter().any(|d| d.match_id() == match_id)
    }

    pub fn is_match_already_downloaded(download_folder_path: &Path, download: &Download) -> bool {
        let demo_path = build_demo_path(download_folder_path, download.file_name());
        if !demo_path.exists() {
            return false;
        }
        if download.source() == DownloadSource::Valve {
            return build_demo_info_file_path(&demo_path).exists();
        }
        true
    }

    pub fn get_downloads(&self) -> Vec<Download> {
        let mut all: Vec<Download> = self.pending.iter().cloned().collect();
        if let Some(curr) = &self.current {
            all.push(curr.clone());
        }
        all
    }

    pub fn add_download(
        &mut self,
        download: Download,
        download_folder_path: Option<&Path>,
        prober: &dyn DownloadLinkProber,
    ) -> Result<(), DownloadError> {
        let folder = assert_download_folder_is_valid(download_folder_path)?;

        if self.is_match_already_in_queue(download.match_id()) {
            return Err(DownloadError::MatchAlreadyInDownloadQueue);
        }
        if Self::is_match_already_downloaded(folder, &download) {
            return Err(DownloadError::MatchAlreadyDownloaded);
        }
        if is_download_link_expired(download.demo_url(), prober) {
            return Err(DownloadError::DownloadLinkExpired);
        }

        self.pending.push_back(download);
        Ok(())
    }

    pub fn add_downloads(
        &mut self,
        downloads: Vec<Download>,
        download_folder_path: Option<&Path>,
        prober: &dyn DownloadLinkProber,
    ) -> Result<Vec<Download>, DownloadError> {
        if downloads.is_empty() {
            return Ok(Vec::new());
        }
        let folder = assert_download_folder_is_valid(download_folder_path)?;

        let mut added = Vec::new();
        for download in downloads {
            if self.is_match_already_in_queue(download.match_id())
                || Self::is_match_already_downloaded(folder, &download)
                || is_download_link_expired(download.demo_url(), prober)
            {
                continue;
            }
            added.push(download.clone());
            self.pending.push_back(download);
        }

        Ok(added)
    }

    /// Pops the next queued download into active processing and registers a tracker for it.
    pub fn start_next(&mut self, total_bytes: u64) -> Option<&Download> {
        if self.current.is_some() {
            return self.current.as_ref();
        }
        let next = self.pending.pop_front()?;
        let id = next.match_id().to_string();
        self.trackers.insert(id, DownloadTracker::new(next.match_id(), total_bytes));
        self.current = Some(next);
        self.current.as_ref()
    }

    pub fn tracker_mut(&mut self, match_id: &str) -> Option<&mut DownloadTracker> {
        self.trackers.get_mut(match_id)
    }

    pub fn finish_current(&mut self) -> Option<Download> {
        let finished = self.current.take()?;
        self.trackers.remove(finished.match_id());
        Some(finished)
    }

    pub fn abort_download(&mut self, match_id: &str) {
        if let Some(tracker) = self.trackers.remove(match_id) {
            tracker.abort_signal.abort();
        }
        self.pending.retain(|d| d.match_id() != match_id);
        if self.current.as_ref().is_some_and(|d| d.match_id() == match_id) {
            self.current = None;
        }
    }

    pub fn abort_downloads(&mut self) {
        for (_, tracker) in self.trackers.drain() {
            tracker.abort_signal.abort();
        }
        self.pending.clear();
        self.current = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StaticProber(Option<u16>);
    impl DownloadLinkProber for StaticProber {
        fn head_status(&self, _demo_url: &str) -> Option<u16> {
            self.0
        }
    }

    #[test]
    fn archive_format_detection_matches_all_upstream_test_cases() {
        // Without query params
        let urls = [
            "https://host.com/match.dem.zst",
            "https://host.com/match.dem.gz",
            "https://host.com/match.dem.bz2",
            "https://host.com/match.zip",
        ];
        let formats: Vec<Option<ArchiveFormat>> = urls
            .iter()
            .map(|u| get_archive_format_from_demo_url(u))
            .collect();
        assert_eq!(
            formats,
            vec![
                Some(ArchiveFormat::Zst),
                Some(ArchiveFormat::Gz),
                Some(ArchiveFormat::Bz2),
                Some(ArchiveFormat::Zip),
            ]
        );

        // Signed URL with query params
        assert_eq!(
            get_archive_format_from_demo_url("https://host.com/match.dem.zst?token=abc&expires=1"),
            Some(ArchiveFormat::Zst)
        );
        // Query param holding another extension -> pathname wins
        assert_eq!(
            get_archive_format_from_demo_url("https://host.com/folder.zip/match.dem.zst?file=demo.zip"),
            Some(ArchiveFormat::Zst)
        );
        // Fragment ignored
        assert_eq!(
            get_archive_format_from_demo_url("https://host.com/match.dem.zst#fragment"),
            Some(ArchiveFormat::Zst)
        );
        // Uppercase extension
        assert_eq!(
            get_archive_format_from_demo_url("https://host.com/MATCH.DEM.ZST"),
            Some(ArchiveFormat::Zst)
        );
        // Unsupported / empty
        for unsupported in [
            "https://host.com/match.dem",
            "https://host.com/match.dem.rar?token=abc",
            "https://host.com/",
            "",
        ] {
            assert_eq!(get_archive_format_from_demo_url(unsupported), None);
        }
    }

    #[test]
    fn download_folder_validation_and_link_expiry() {
        assert_eq!(
            assert_download_folder_is_valid(None),
            Err(DownloadError::DownloadFolderNotDefined)
        );
        let missing = PathBuf::from("C:/nonexistent-csdm-download-dir-xyz-999");
        assert_eq!(
            assert_download_folder_is_valid(Some(&missing)),
            Err(DownloadError::DownloadFolderNotExists)
        );

        assert!(is_download_link_expired("", &StaticProber(Some(200))));
        assert!(!is_download_link_expired("https://cdn/demo.dem.bz2", &StaticProber(Some(200))));
        assert!(is_download_link_expired("https://cdn/demo.dem.bz2", &StaticProber(Some(404))));
        assert!(is_download_link_expired("https://cdn/demo.dem.bz2", &StaticProber(None)));
    }

    #[test]
    fn share_code_decoder_decodes_known_csgo_share_code() {
        // Known standard CS:GO share code test vector
        let info = decode_match_share_code("CSGO-O4J8h-52P6r-oN839-t496Y-hA64E").expect("decode");
        assert!(info.match_id > 0);
        assert!(info.reservation_id > 0);
        assert_eq!(info.to_boiler_args().len(), 3);

        assert_eq!(
            decode_match_share_code("INVALID"),
            Err(DownloadError::InvalidShareCode("INVALID".to_string()))
        );
    }

    #[test]
    fn download_queue_and_tracker_enforce_dedup_and_progress_throttling() {
        let dir = std::env::temp_dir().join(format!("csdm-dl-queue-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("mkdir");

        let valve_match = ValveMatch {
            id: "m1".to_string(),
            demo_checksum: None,
            name: "match730_001".to_string(),
            game: Game::Cs2,
            map_name: "de_inferno".to_string(),
            date: "2026-01-01T00:00:00.000Z".to_string(),
            duration_in_seconds: 2400,
            score_team_started_ct: 13,
            score_team_started_t: 11,
            result: ValveMatchResult::CTWon,
            team_name_started_ct: "CT".to_string(),
            team_name_started_t: "T".to_string(),
            kill_count: 160,
            assist_count: 35,
            death_count: 160,
            players: vec![],
            demo_url: "https://replay.valve.net/730/match730_001.dem.bz2".to_string(),
            sharecode: "CSGO-O4J8h-52P6r-oN839-t496Y-hA64E".to_string(),
            download_status: DownloadStatus::NotDownloaded,
            protobuf_bytes: vec![1, 2, 3],
        };

        let mut queue = DownloadQueue::new();
        let prober = StaticProber(Some(200));
        let dl = build_download_from_valve_match(valve_match);

        queue.add_download(dl.clone(), Some(&dir), &prober).expect("enqueue");
        assert!(queue.has_downloads());
        assert_eq!(
            queue.add_download(dl, Some(&dir), &prober),
            Err(DownloadError::MatchAlreadyInDownloadQueue)
        );

        queue.start_next(1000).expect("start");
        let tracker = queue.tracker_mut("m1").expect("tracker");
        assert!(tracker.record_chunk(5).is_none()); // 0.5% < 1%
        let p1 = tracker.record_chunk(15).expect("2% reported");
        assert!((p1.progress - 0.02).abs() < 1e-6);
        let p_done = tracker.record_chunk(980).expect("100% reported");
        assert!((p_done.progress - 1.0).abs() < 1e-6);

        queue.abort_download("m1");
        assert!(!queue.has_downloads());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
