// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/comments/comment-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/comments/fetch-comments.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/comments/fetch-rounds-comment.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/comments/insert-or-update-comment.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/comments/insert-or-update-player-comment.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/comments/insert-or-update-round-comment.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/comments/player-comments-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/comments/round-comments-table.ts

use super::types::{SqlQuery, SqlValue};
use serde::{Deserialize, Serialize};

pub const COMMENTS_TABLE: &str = "comments";
pub const PLAYER_COMMENTS_TABLE: &str = "player_comments";
pub const ROUND_COMMENTS_TABLE: &str = "round_comments";

/// Row schema matching `CommentTable` / `CommentRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentRow {
    pub checksum: String,
    pub comment: String,
}

/// Row schema matching `PlayerCommentTable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerCommentRow {
    pub steam_id: String,
    pub comment: String,
}

/// Row schema matching `RoundCommentTable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundCommentRow {
    pub match_checksum: String,
    pub number: i32,
    pub comment: String,
}

/// SQL builder for `fetchComments`.
pub fn build_fetch_comments_query() -> SqlQuery {
    SqlQuery::simple("SELECT * FROM \"comments\"")
}

/// SQL builder for `fetchRoundsComment`.
pub fn build_fetch_rounds_comment_query(checksum: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT \"match_checksum\", \"number\", \"comment\" FROM \"round_comments\" WHERE \"match_checksum\" = $1 ORDER BY \"number\"",
        vec![SqlValue::from(checksum)],
    )
}

/// SQL builder for `insertOrUpdateComment`.
pub fn build_upsert_comment_query(checksum: &str, comment: &str) -> SqlQuery {
    SqlQuery::new(
        "INSERT INTO \"comments\" (\"checksum\", \"comment\") VALUES ($1, $2) ON CONFLICT (\"checksum\") DO UPDATE SET \"comment\" = EXCLUDED.\"comment\"",
        vec![SqlValue::from(checksum), SqlValue::from(comment)],
    )
}

/// SQL builder for `insertOrUpdatePlayerComment`.
pub fn build_upsert_player_comment_query(steam_id: &str, comment: &str) -> SqlQuery {
    SqlQuery::new(
        "INSERT INTO \"player_comments\" (\"steam_id\", \"comment\") VALUES ($1, $2) ON CONFLICT (\"steam_id\") DO UPDATE SET \"comment\" = EXCLUDED.\"comment\"",
        vec![SqlValue::from(steam_id), SqlValue::from(comment)],
    )
}

/// SQL builder for `insertOrUpdateRoundComment`.
pub fn build_upsert_round_comment_query(checksum: &str, number: i32, comment: &str) -> SqlQuery {
    SqlQuery::new(
        "INSERT INTO \"round_comments\" (\"match_checksum\", \"number\", \"comment\") VALUES ($1, $2, $3) ON CONFLICT (\"match_checksum\", \"number\") DO UPDATE SET \"comment\" = EXCLUDED.\"comment\"",
        vec![
            SqlValue::from(checksum),
            SqlValue::from(number),
            SqlValue::from(comment),
        ],
    )
}
