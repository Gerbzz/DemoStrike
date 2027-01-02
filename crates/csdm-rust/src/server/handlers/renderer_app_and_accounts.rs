// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/initialize-application-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/abort-current-task-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/navigate-to-demo-or-match-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/bans/fetch-ban-stats-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/filesystem/write-base64-file-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/add-5eplay-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/delete-5eplay-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/fetch-last-5eplay-matches-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/update-current-5eplay-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/add-faceit-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/delete-faceit-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/fetch-last-faceit-matches-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/update-current-faceit-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/add-renown-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/delete-renown-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/fetch-last-renown-matches-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/update-current-renown-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/steam-accounts/add-ignored-steam-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/steam-accounts/delete-ignored-steam-account-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/steam-accounts/update-steam-account-name-handler.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::{handle_error, throw_error_message, HandlerResult, RuntimeError};
use super::runtime::HandlerRuntime;
use super::types::{
    Analysis, BanStats, Camera, Download, FaceitAccount, FiveEPlayAccount, IgnoredSteamAccount,
    Map, RenownAccount, ServerPushMessage, ServerPushMessageName, Tag, Video,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/initialize-application-handler.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeApplicationSuccessPayload {
    pub match_checksums: Vec<String>,
    pub maps: Vec<Map>,
    pub cameras: Vec<Camera>,
    pub analyses: Vec<Analysis>,
    pub tags: Vec<Tag>,
    pub settings: Value,
    pub faceit_accounts: Vec<FaceitAccount>,
    pub five_e_play_accounts: Vec<FiveEPlayAccount>,
    pub renown_accounts: Vec<RenownAccount>,
    pub downloads: Vec<Download>,
    pub ignored_steam_accounts: Vec<IgnoredSteamAccount>,
    pub videos: Vec<Video>,
    pub is_video_queue_paused: bool,
}

pub fn initialize_application_handler(
    runtime: &mut impl HandlerRuntime,
) -> HandlerResult<InitializeApplicationSuccessPayload> {
    let mut run = || -> Result<InitializeApplicationSuccessPayload, RuntimeError> {
        let settings = runtime.initialize_settings()?;
        let maps = runtime.fetch_maps()?;
        let cameras = runtime.fetch_cameras()?;
        let tags = runtime.fetch_tags()?;
        let match_checksums = runtime.fetch_match_checksums()?;
        let faceit_accounts = runtime.fetch_faceit_accounts()?;
        let five_e_play_accounts = runtime.fetch_5eplay_accounts()?;
        let renown_accounts = runtime.fetch_renown_accounts()?;
        let ignored_steam_accounts = runtime.fetch_ignored_steam_accounts()?;

        let payload = InitializeApplicationSuccessPayload {
            maps,
            cameras,
            tags,
            match_checksums,
            settings,
            faceit_accounts,
            five_e_play_accounts,
            renown_accounts,
            ignored_steam_accounts,
            analyses: runtime.get_analyses(),
            downloads: runtime.get_downloads(),
            videos: runtime.get_videos(),
            is_video_queue_paused: runtime.is_video_queue_paused(),
        };

        runtime.start_background_tasks();
        Ok(payload)
    };

    run().map_err(|err| throw_error_message(&err, "App initialization error"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/abort-current-task-handler.ts
pub fn abort_current_task_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<()> {
    runtime.abort_renderer_controller();
    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/navigate-to-demo-or-match-handler.ts
pub fn navigate_to_demo_or_match_handler(
    runtime: &mut impl HandlerRuntime,
    demo_path: String,
) -> HandlerResult<()> {
    let is_in_db = runtime
        .is_demo_by_path_in_database(&demo_path)
        .map_err(|err| throw_error_message(&err, "Error checking if demo is in database"))?;

    if is_in_db {
        let checksum = runtime
            .get_demo_checksum_from_demo_path(&demo_path)
            .map_err(|err| throw_error_message(&err, "Error reading demo checksum"))?;
        runtime.send_push_message(ServerPushMessage::with_payload(
            ServerPushMessageName::NavigateToMatch,
            &checksum,
        ));
    } else {
        runtime.send_push_message(ServerPushMessage::with_payload(
            ServerPushMessageName::NavigateToDemo,
            &demo_path,
        ));
    }
    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/bans/fetch-ban-stats-handler.ts
pub fn fetch_ban_stats_handler(runtime: &impl HandlerRuntime) -> HandlerResult<BanStats> {
    runtime
        .fetch_ban_stats()
        .map_err(|err| handle_error(&err, "Error while fetching ban stats"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/filesystem/write-base64-file-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteBase64FilePayload {
    pub file_path: String,
    pub data: String,
}

pub fn write_base64_file_handler(
    runtime: &mut impl HandlerRuntime,
    payload: WriteBase64FilePayload,
) -> HandlerResult<()> {
    runtime
        .write_base64_file(&payload.file_path, &payload.data)
        .map_err(|err| throw_error_message(&err, "Error writing base64 file"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/add-5eplay-account-handler.ts
pub fn add_5eplay_account_handler(
    runtime: &mut impl HandlerRuntime,
    domain_id: String,
) -> HandlerResult<FiveEPlayAccount> {
    runtime.add_5eplay_account(&domain_id).map_err(|err| {
        handle_error(
            &err,
            &format!("Error while adding 5EPlay account with domain id {domain_id}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/delete-5eplay-account-handler.ts
pub fn delete_5eplay_account_handler(
    runtime: &mut impl HandlerRuntime,
    account_id: String,
) -> HandlerResult<Vec<FiveEPlayAccount>> {
    let mut run = || -> Result<Vec<FiveEPlayAccount>, RuntimeError> {
        runtime.delete_5eplay_account(&account_id)?;
        runtime.fetch_5eplay_accounts()
    };
    run().map_err(|err| {
        handle_error(
            &err,
            &format!("Error while deleting 5EPlay account with id {account_id}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/fetch-last-5eplay-matches-handler.ts
pub fn fetch_last_5eplay_matches_handler(
    runtime: &impl HandlerRuntime,
    account_id: String,
) -> HandlerResult<Vec<Value>> {
    runtime
        .fetch_last_5eplay_matches(&account_id)
        .map_err(|err| handle_error(&err, "Error while fetching last 5Eplay matches"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/update-current-5eplay-account-handler.ts
pub fn update_current_5eplay_account_handler(
    runtime: &mut impl HandlerRuntime,
    account_id: String,
) -> HandlerResult<Vec<FiveEPlayAccount>> {
    let mut run = || -> Result<Vec<FiveEPlayAccount>, RuntimeError> {
        runtime.update_current_5eplay_account(&account_id)?;
        runtime.fetch_5eplay_accounts()
    };
    run().map_err(|err| {
        handle_error(
            &err,
            &format!("Error while updating current 5EPlay account with id {account_id}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/add-faceit-account-handler.ts
pub fn add_faceit_account_handler(
    runtime: &mut impl HandlerRuntime,
    nickname: String,
) -> HandlerResult<FaceitAccount> {
    runtime.add_faceit_account(&nickname).map_err(|err| {
        handle_error(
            &err,
            &format!("Error while adding FACEIT account with nickname {nickname}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/delete-faceit-account-handler.ts
pub fn delete_faceit_account_handler(
    runtime: &mut impl HandlerRuntime,
    account_id: String,
) -> HandlerResult<Vec<FaceitAccount>> {
    let mut run = || -> Result<Vec<FaceitAccount>, RuntimeError> {
        runtime.delete_faceit_account(&account_id)?;
        runtime.fetch_faceit_accounts()
    };
    run().map_err(|err| {
        handle_error(
            &err,
            &format!("Error while deleting FACEIT account with id {account_id}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/fetch-last-faceit-matches-handler.ts
pub fn fetch_last_faceit_matches_handler(
    runtime: &impl HandlerRuntime,
    account_id: String,
) -> HandlerResult<Vec<Value>> {
    runtime
        .fetch_last_faceit_matches(&account_id)
        .map_err(|err| handle_error(&err, "Error while fetching last FACEIT matches"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/update-current-faceit-account-handler.ts
pub fn update_current_faceit_account_handler(
    runtime: &mut impl HandlerRuntime,
    account_id: String,
) -> HandlerResult<Vec<FaceitAccount>> {
    let mut run = || -> Result<Vec<FaceitAccount>, RuntimeError> {
        runtime.update_current_faceit_account(&account_id)?;
        runtime.fetch_faceit_accounts()
    };
    run().map_err(|err| {
        handle_error(
            &err,
            &format!("Error while updating current FACEIT account with id {account_id}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/add-renown-account-handler.ts
pub fn add_renown_account_handler(
    runtime: &mut impl HandlerRuntime,
    steam_id: String,
) -> HandlerResult<RenownAccount> {
    runtime.add_renown_account(&steam_id).map_err(|err| {
        handle_error(
            &err,
            &format!("Error while adding Renown account with steam id {steam_id}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/delete-renown-account-handler.ts
pub fn delete_renown_account_handler(
    runtime: &mut impl HandlerRuntime,
    steam_id: String,
) -> HandlerResult<Vec<RenownAccount>> {
    let mut run = || -> Result<Vec<RenownAccount>, RuntimeError> {
        runtime.delete_renown_account(&steam_id)?;
        runtime.fetch_renown_accounts()
    };
    run().map_err(|err| {
        handle_error(
            &err,
            &format!("Error while deleting Renown account with Steam ID {steam_id}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/fetch-last-renown-matches-handler.ts
pub fn fetch_last_renown_matches_handler(
    runtime: &impl HandlerRuntime,
    steam_id: String,
) -> HandlerResult<Vec<Value>> {
    runtime
        .fetch_last_renown_matches(&steam_id)
        .map_err(|err| handle_error(&err, "Error while fetching last Renown matches"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/update-current-renown-account-handler.ts
pub fn update_current_renown_account_handler(
    runtime: &mut impl HandlerRuntime,
    steam_id: String,
) -> HandlerResult<Vec<RenownAccount>> {
    let mut run = || -> Result<Vec<RenownAccount>, RuntimeError> {
        runtime.update_current_renown_account(&steam_id)?;
        runtime.fetch_renown_accounts()
    };
    run().map_err(|err| {
        handle_error(
            &err,
            &format!("Error while updating current Renown account with Steam ID {steam_id}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/steam-accounts/add-ignored-steam-account-handler.ts
pub fn add_ignored_steam_account_handler(
    runtime: &mut impl HandlerRuntime,
    steam_identifier: String,
) -> HandlerResult<IgnoredSteamAccount> {
    let ignored_account = runtime
        .add_ignored_steam_account(&steam_identifier)
        .map_err(|err| {
            handle_error(
                &err,
                &format!(
                    "Error while adding Steam account to ignored accounts with identifier {steam_identifier}"
                ),
            )
        })?;

    runtime.send_push_message(ServerPushMessage::empty(
        ServerPushMessageName::IgnoredSteamAccountsChanged,
    ));

    Ok(ignored_account)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/steam-accounts/delete-ignored-steam-account-handler.ts
pub fn delete_ignored_steam_account_handler(
    runtime: &mut impl HandlerRuntime,
    steam_id: String,
) -> HandlerResult<()> {
    runtime.delete_ignored_steam_account(&steam_id).map_err(|err| {
        handle_error(
            &err,
            &format!("Error while deleting ignored Steam account with Steam id {steam_id}"),
        )
    })?;

    runtime.send_push_message(ServerPushMessage::empty(
        ServerPushMessageName::IgnoredSteamAccountsChanged,
    ));

    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/steam-accounts/update-steam-account-name-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSteamAccountNamePayload {
    pub steam_id: String,
    pub name: String,
}

pub fn update_steam_account_name_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateSteamAccountNamePayload,
) -> HandlerResult<String> {
    runtime
        .update_steam_account_name(&payload.steam_id, &payload.name)
        .map_err(|err| handle_error(&err, "Error while updating steam account name"))
}
