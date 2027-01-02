// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/errors/round-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/invalid-steam-community-url.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/steam-account-already-ignored.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/steam-account-name-too-long.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/steam-account-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/invalid-tag-color.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-name-already-taken.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-name-too-long.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-name-too-short.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/error/team-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/teams/errors/duplicate-team-name-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/teams/errors/teams-not-found.ts

use thiserror::Error;
use super::types::error_code;

/// Typed domain errors for all `part_4` database modules.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DatabaseDomainError {
    #[error("Round not found")]
    RoundNotFound,

    #[error("Invalid Steam community URL")]
    InvalidSteamCommunityUrl,

    #[error("Steam account is already ignored")]
    SteamAccountAlreadyIgnored,

    #[error("Steam account name too long")]
    SteamAccountNameTooLong,

    #[error("Steam account not found")]
    SteamAccountNotFound,

    #[error("Invalid tag color")]
    InvalidTagColor,

    #[error("Tag name already taken")]
    TagNameAlreadyTaken,

    #[error("Tag name too long")]
    TagNameTooLong,

    #[error("Tag name too short")]
    TagNameTooShort,

    #[error("Tag not found")]
    TagNotFound,

    #[error("Team not found")]
    TeamNotFound,

    #[error("Team names must be different (got: {team_name})")]
    DuplicateTeamName { team_name: String },

    #[error("Teams not found")]
    TeamsNotFound,
}

impl DatabaseDomainError {
    pub const fn code(&self) -> u16 {
        match self {
            Self::RoundNotFound => error_code::ROUND_NOT_FOUND,
            Self::InvalidSteamCommunityUrl => error_code::INVALID_STEAM_COMMUNITY_URL,
            Self::SteamAccountAlreadyIgnored => error_code::STEAM_ACCOUNT_ALREADY_IGNORED,
            Self::SteamAccountNameTooLong => error_code::STEAM_ACCOUNT_NAME_TOO_LONG,
            Self::SteamAccountNotFound => error_code::STEAM_ACCOUNT_NOT_FOUND,
            Self::InvalidTagColor => error_code::INVALID_TAG_COLOR,
            Self::TagNameAlreadyTaken => error_code::TAG_NAME_ALREADY_TAKEN,
            Self::TagNameTooLong => error_code::TAG_NAME_TOO_LONG,
            Self::TagNameTooShort => error_code::TAG_NAME_TOO_SHORT,
            Self::TagNotFound => error_code::TAG_NOT_FOUND,
            Self::TeamNotFound => error_code::TEAM_NOT_FOUND,
            Self::DuplicateTeamName { .. } => error_code::DUPLICATE_TEAM_NAME,
            Self::TeamsNotFound => error_code::TEAMS_NOT_FOUND,
        }
    }
}
