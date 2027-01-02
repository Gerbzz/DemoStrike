// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/avatar-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/bans-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/comment-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/kill-attributes-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/kill-death-diff-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/leetify-rating-diff-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/rank-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/source-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/cells/tags-cell.tsx
//! Reusable table cell view models and state helpers.

use serde::{Deserialize, Serialize};

use super::display::{PremierRankView, build_premier_rank_view};
use super::helpers::get_player_color_border_class_name;
use super::types::{
    ColumnId, CompetitiveRank, DemoSource, KillAttributesData, PlayerColor, Rank, Tag, ThemeName,
};

// --- table/cells/avatar-cell.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarCellState {
    pub src: String,
    pub default_avatar: String,
    pub player_name: String,
    pub border_class_name: Option<String>,
}

impl AvatarCellState {
    pub fn new(
        avatar_url: Option<&str>,
        default_avatar: impl Into<String>,
        player_name: impl Into<String>,
        player_color: Option<PlayerColor>,
    ) -> Self {
        let default_avatar = default_avatar.into();
        let src = match avatar_url {
            Some(url) if !url.is_empty() => url.to_string(),
            _ => default_avatar.clone(),
        };
        Self {
            src,
            default_avatar,
            player_name: player_name.into(),
            border_class_name: get_player_color_border_class_name(player_color).map(ToOwned::to_owned),
        }
    }

    /// Mirrors `<img onError={() => setSrc(defaultAvatar)} />`.
    pub fn on_error(&mut self) {
        self.src = self.default_avatar.clone();
    }
}

// --- table/cells/bans-cell.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanBadge {
    pub tooltip: String,
    pub class_name: String,
}

pub fn build_bans_cell(
    show_vac_banned: bool,
    show_game_banned: bool,
    show_community_banned: bool,
) -> Vec<BanBadge> {
    let mut badges = Vec::new();
    if show_vac_banned {
        badges.push(BanBadge {
            tooltip: "VAC banned".to_string(),
            class_name: "bg-vac-ban".to_string(),
        });
    }
    if show_game_banned {
        badges.push(BanBadge {
            tooltip: "Game banned".to_string(),
            class_name: "bg-game-ban".to_string(),
        });
    }
    if show_community_banned {
        badges.push(BanBadge {
            tooltip: "Community banned".to_string(),
            class_name: "bg-community-ban".to_string(),
        });
    }
    badges
}

// --- table/cells/comment-cell.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentCellModel {
    pub comment: String,
    pub tooltip_delay_ms: u32,
    pub icon_size: u32,
}

pub fn build_comment_cell(comment: Option<&str>) -> Option<CommentCellModel> {
    let value = comment?;
    if value.is_empty() {
        return None;
    }
    Some(CommentCellModel {
        comment: value.to_string(),
        tooltip_delay_ms: 0,
        icon_size: 12,
    })
}

// --- table/cells/kill-attributes-cell.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KillAttributeBadge {
    pub icon: String,
    pub tooltip: String,
    pub icon_size: u32,
}

pub fn build_kill_attributes_cell(kill: &KillAttributesData) -> Vec<KillAttributeBadge> {
    const ICON_SIZE: u32 = 24;
    let mut badges = Vec::new();
    if kill.is_headshot {
        badges.push(KillAttributeBadge {
            icon: "headshot".to_string(),
            tooltip: "Headshot".to_string(),
            icon_size: ICON_SIZE,
        });
    }
    if kill.penetrated_objects > 0 {
        badges.push(KillAttributeBadge {
            icon: "penetrate".to_string(),
            tooltip: "Wallbang".to_string(),
            icon_size: ICON_SIZE,
        });
    }
    if kill.is_killer_blinded {
        badges.push(KillAttributeBadge {
            icon: "blind".to_string(),
            tooltip: "Blinded".to_string(),
            icon_size: ICON_SIZE,
        });
    }
    if kill.is_killer_airborne {
        badges.push(KillAttributeBadge {
            icon: "jump".to_string(),
            tooltip: "Jump kill".to_string(),
            icon_size: ICON_SIZE,
        });
    }
    badges
}

// --- table/cells/kill-death-diff-cell.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KillDeathDiffModel {
    pub diff: i32,
    pub text: String,
    pub color_class: String,
}

pub fn build_kill_death_diff_cell(kill_count: i32, death_count: i32) -> KillDeathDiffModel {
    let diff = kill_count - death_count;
    let text = if diff > 0 {
        format!("+{diff}")
    } else {
        diff.to_string()
    };
    let color_class = if diff == 0 {
        "text-gray-800"
    } else if diff > 0 {
        "text-green-700"
    } else {
        "text-red-400"
    };
    KillDeathDiffModel {
        diff,
        text,
        color_class: color_class.to_string(),
    }
}

// --- table/cells/leetify-rating-diff-cell.tsx ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeetifyRatingDiffModel {
    pub diff: f64,
    pub text: String,
    pub color: String,
}

pub fn get_leetify_rating_color(diff: f64) -> &'static str {
    if diff > 5.0 {
        "#7bdbbc" // great
    } else if diff > 2.0 {
        "#addb85" // good
    } else if diff > -2.0 {
        "#bebebe" // average
    } else if diff > -5.0 {
        "#fdd97c" // subpar
    } else {
        "#fd947c" // poor
    }
}

pub fn build_leetify_rating_diff_cell(leetify_rating: Option<f64>) -> Option<LeetifyRatingDiffModel> {
    let diff = leetify_rating?;
    let text = if diff > 0.0 {
        format!("+{diff}")
    } else {
        diff.to_string()
    };
    Some(LeetifyRatingDiffModel {
        diff,
        text,
        color: get_leetify_rating_color(diff).to_string(),
    })
}

// --- table/cells/rank-cell.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RankCellView {
    Premier(PremierRankView),
    Competitive {
        rank: Rank,
        rank_name: String,
        image_src: String,
    },
}

pub fn build_rank_cell(rank: Rank, images_folder_path: &str) -> RankCellView {
    if rank > CompetitiveRank::GlobalElite as i32 {
        return RankCellView::Premier(build_premier_rank_view(rank));
    }
    let rank_name = CompetitiveRank::from_i32(rank)
        .map(CompetitiveRank::name)
        .unwrap_or("Unranked")
        .to_string();
    RankCellView::Competitive {
        rank,
        rank_name,
        image_src: format!("{images_folder_path}/ranks/{rank}.png"),
    }
}

// --- table/cells/source-cell.tsx ---

pub fn get_demo_source_image_filename(source: DemoSource, theme: ThemeName) -> String {
    let is_dark = theme == ThemeName::Dark;
    match source {
        DemoSource::Cevo
        | DemoSource::Esea
        | DemoSource::Esl
        | DemoSource::FaceIt
        | DemoSource::Popflash
        | DemoSource::Valve
        | DemoSource::Esportal
        | DemoSource::Fastcup
        | DemoSource::Gamersclub
        | DemoSource::PerfectWorld
        | DemoSource::Renown
        | DemoSource::Pracc
        | DemoSource::Esportligaen
        | DemoSource::Xplay => {
            if is_dark {
                format!("{}-white.png", source.as_str())
            } else {
                format!("{}-black.png", source.as_str())
            }
        }
        DemoSource::Challengermode => "challengermode.png".to_string(),
        DemoSource::Ebot => "ebot.png".to_string(),
        DemoSource::Esplay => "esplay.png".to_string(),
        DemoSource::FiveEPlay => "5eplay.png".to_string(),
        DemoSource::MatchZy => "matchzy.png".to_string(),
        DemoSource::Unknown => "unknown.png".to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCellModel {
    pub source: DemoSource,
    pub src: String,
    pub alt: String,
    pub title: String,
}

pub fn build_source_cell(
    source: DemoSource,
    theme: ThemeName,
    images_folder_path: &str,
) -> SourceCellModel {
    let file_name = get_demo_source_image_filename(source, theme);
    SourceCellModel {
        source,
        src: format!("file://{images_folder_path}/sources/{file_name}"),
        alt: source.as_str().to_string(),
        title: source.display_name().to_string(),
    }
}

// --- table/cells/tags-cell.tsx ---

pub const TAGS_CELL_MAX_VISIBLE_COUNT: usize = 4;
pub const TAGS_CELL_Y_OFFSET_PX: u32 = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PositionedTagIndicator {
    pub tag: Tag,
    pub top_px: u32,
}

pub fn build_tags_cell(all_tags: &[Tag], row_tag_ids: &[ColumnId]) -> Vec<PositionedTagIndicator> {
    all_tags
        .iter()
        .filter(|tag| row_tag_ids.contains(&tag.id))
        .take(TAGS_CELL_MAX_VISIBLE_COUNT)
        .enumerate()
        .map(|(index, tag)| {
            let top_px = if index == 0 {
                TAGS_CELL_Y_OFFSET_PX
            } else {
                (index as u32) * TAGS_CELL_Y_OFFSET_PX + TAGS_CELL_Y_OFFSET_PX
            };
            PositionedTagIndicator {
                tag: tag.clone(),
                top_px,
            }
        })
        .collect()
}
