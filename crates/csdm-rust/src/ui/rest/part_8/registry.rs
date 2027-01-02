//! Unified lookup registry for all 112 SVG icons and 1 composite icon component in `ui_rest_part_8`.

use chrono::Utc;
use super::general_icons_a::{
    AIRBORNE_KILL_ICON,
    ARMOR_ICON,
    ARMOR_WITH_HELMET_ICON,
    ARROW_DOWN_LONG_ICON,
    ARROW_UP_LONG_ICON,
    BARS_ICON,
    BLIND_ICON,
    CALENDAR_ICON,
    CHECK_CIRCLE_ICON,
    CHECK_ICON,
    CHEVRON_DOWN_ICON,
    CLOCK_ICON,
    COGS_ICON,
    COMMENT_DOTS_ICON,
    COUNTER_TERRORIST_ICON,
    CROSS_ICON,
    DATABASE_SEARCH_ICON,
    DEM_FILE_ICON,
    DOWNLOAD_ICON,
    DRAG_ICON,
    ELIMINATION_HEADSHOT_ICON,
    ELIMINATION_ICON,
    ELLIPSIS_VERTICAL_ICON,
    ERASER_ICON,
    EXCLAMATION_TRIANGLE_ICON,
    EXPIRED_ICON,
    EXPLOSION_ICON,
    FILE_CORRUPTED_ICON,
    FLAG_ICON,
    FLASHBANG_ASSIST_ICON,
    FOCUS_ICON,
    FOLDER_ICON,
    HEADSHOT_ICON,
};
use super::general_icons_b::{
    HOSTAGE_RESCUED_ICON,
    JUMP_ICON,
    LEFT_ARROW_ICON,
    MAP_ICON,
    MAXIMIZE_ICON,
    MINIMIZE_ICON,
    NOSCOPE_ICON,
    PAUSE_ICON,
    PENCIL_ICON,
    PENDING_ICON,
    PENETRATE_ICON,
    PLAY_CIRCLE_ICON,
    PLAY_ICON,
    PLAYER_ICON,
    QUESTION_ICON,
    REVENGE_ICON,
    RIGHT_ARROW_ICON,
    SHIELD_ICON,
    SOUND_CROSS,
    SOUND_ICON,
    STAR_ICON,
    STEP_BACKWARD_ICON,
    STEP_FORWARD_ICON,
    SYNC_ICON,
    TAG_ICON,
    TEAM_ICON,
    TERRORIST_ICON,
    THROUGH_SMOKE_KILL_ICON,
    TIMES_CIRCLE,
    UPDATE_ICON,
    USER_ICON,
    VIDEO_ICON,
};
use super::round_end_reason_icon::ROUND_END_REASON_ICON_COMPONENT;
use super::types::{
    CompositeIconDescriptor, IconCategory, IconDescriptor, IconRegistrySnapshot, SvgIconError,
    SvgProps,
};
use super::weapon_icons_a::{
    AK47_ICON,
    AUG_ICON,
    AWP_ICON,
    BIZON_ICON,
    BOMB_ICON,
    CZ75A_ICON,
    DEAGLE_ICON,
    DECOY_ICON,
    DEFUSER_ICON,
    DUAL_ELITE_ICON,
    FAMAS_ICON,
    FIVE_SEVEN_ICON,
    FLASHBANG_ICON,
    G3SG1_ICON,
    GALILAR_ICON,
    GLOCK_ICON,
    HE_GRENADE_ICON,
    HELMET_ICON,
    INCENDIARY_GRENADE_ICON,
    KEVLAR_ICON,
    KNIFE_ICON,
    M249_ICON,
    M4A1_ICON,
    M4A4_ICON,
};
use super::weapon_icons_b::{
    MAC10_ICON,
    MAG7_ICON,
    MOLOTOV_ICON,
    MP5SD_ICON,
    MP7_ICON,
    MP9_ICON,
    NEGEV_ICON,
    NOVA_ICON,
    P2000_ICON,
    P250_ICON,
    P90_ICON,
    REVOLVER_ICON,
    SAWED_OFF_ICON,
    SCAR20_ICON,
    SG553_ICON,
    SMOKE_GRENADE_ICON,
    SSG08_ICON,
    TEC9_ICON,
    UMP45_ICON,
    USPS_ICON,
    WORLD_ICON,
    XM1014_ICON,
    ZEUS_ICON,
};

/// All 65 standalone general SVG icon descriptors.
pub const GENERAL_ICONS: &[&IconDescriptor] = &[
    &AIRBORNE_KILL_ICON,
    &ARMOR_ICON,
    &ARMOR_WITH_HELMET_ICON,
    &ARROW_DOWN_LONG_ICON,
    &ARROW_UP_LONG_ICON,
    &BARS_ICON,
    &BLIND_ICON,
    &CALENDAR_ICON,
    &CHECK_CIRCLE_ICON,
    &CHECK_ICON,
    &CHEVRON_DOWN_ICON,
    &CLOCK_ICON,
    &COGS_ICON,
    &COMMENT_DOTS_ICON,
    &COUNTER_TERRORIST_ICON,
    &CROSS_ICON,
    &DATABASE_SEARCH_ICON,
    &DEM_FILE_ICON,
    &DOWNLOAD_ICON,
    &DRAG_ICON,
    &ELIMINATION_HEADSHOT_ICON,
    &ELIMINATION_ICON,
    &ELLIPSIS_VERTICAL_ICON,
    &ERASER_ICON,
    &EXCLAMATION_TRIANGLE_ICON,
    &EXPIRED_ICON,
    &EXPLOSION_ICON,
    &FILE_CORRUPTED_ICON,
    &FLAG_ICON,
    &FLASHBANG_ASSIST_ICON,
    &FOCUS_ICON,
    &FOLDER_ICON,
    &HEADSHOT_ICON,
    &HOSTAGE_RESCUED_ICON,
    &JUMP_ICON,
    &LEFT_ARROW_ICON,
    &MAP_ICON,
    &MAXIMIZE_ICON,
    &MINIMIZE_ICON,
    &NOSCOPE_ICON,
    &PAUSE_ICON,
    &PENCIL_ICON,
    &PENDING_ICON,
    &PENETRATE_ICON,
    &PLAY_CIRCLE_ICON,
    &PLAY_ICON,
    &PLAYER_ICON,
    &QUESTION_ICON,
    &REVENGE_ICON,
    &RIGHT_ARROW_ICON,
    &SHIELD_ICON,
    &SOUND_CROSS,
    &SOUND_ICON,
    &STAR_ICON,
    &STEP_BACKWARD_ICON,
    &STEP_FORWARD_ICON,
    &SYNC_ICON,
    &TAG_ICON,
    &TEAM_ICON,
    &TERRORIST_ICON,
    &THROUGH_SMOKE_KILL_ICON,
    &TIMES_CIRCLE,
    &UPDATE_ICON,
    &USER_ICON,
    &VIDEO_ICON,
];

/// All 47 CS weapon silhouette SVG icon descriptors.
pub const WEAPON_ICONS: &[&IconDescriptor] = &[
    &AK47_ICON,
    &AUG_ICON,
    &AWP_ICON,
    &BIZON_ICON,
    &BOMB_ICON,
    &CZ75A_ICON,
    &DEAGLE_ICON,
    &DECOY_ICON,
    &DEFUSER_ICON,
    &DUAL_ELITE_ICON,
    &FAMAS_ICON,
    &FIVE_SEVEN_ICON,
    &FLASHBANG_ICON,
    &G3SG1_ICON,
    &GALILAR_ICON,
    &GLOCK_ICON,
    &HE_GRENADE_ICON,
    &HELMET_ICON,
    &INCENDIARY_GRENADE_ICON,
    &KEVLAR_ICON,
    &KNIFE_ICON,
    &M249_ICON,
    &M4A1_ICON,
    &M4A4_ICON,
    &MAC10_ICON,
    &MAG7_ICON,
    &MOLOTOV_ICON,
    &MP5SD_ICON,
    &MP7_ICON,
    &MP9_ICON,
    &NEGEV_ICON,
    &NOVA_ICON,
    &P2000_ICON,
    &P250_ICON,
    &P90_ICON,
    &REVOLVER_ICON,
    &SAWED_OFF_ICON,
    &SCAR20_ICON,
    &SG553_ICON,
    &SMOKE_GRENADE_ICON,
    &SSG08_ICON,
    &TEC9_ICON,
    &UMP45_ICON,
    &USPS_ICON,
    &WORLD_ICON,
    &XM1014_ICON,
    &ZEUS_ICON,
];

/// All 112 SVG icon descriptors exported by shard `ui_rest_part_8`.
pub const ALL_ICONS: &[&IconDescriptor] = &[
    &AIRBORNE_KILL_ICON,
    &ARMOR_ICON,
    &ARMOR_WITH_HELMET_ICON,
    &ARROW_DOWN_LONG_ICON,
    &ARROW_UP_LONG_ICON,
    &BARS_ICON,
    &BLIND_ICON,
    &CALENDAR_ICON,
    &CHECK_CIRCLE_ICON,
    &CHECK_ICON,
    &CHEVRON_DOWN_ICON,
    &CLOCK_ICON,
    &COGS_ICON,
    &COMMENT_DOTS_ICON,
    &COUNTER_TERRORIST_ICON,
    &CROSS_ICON,
    &DATABASE_SEARCH_ICON,
    &DEM_FILE_ICON,
    &DOWNLOAD_ICON,
    &DRAG_ICON,
    &ELIMINATION_HEADSHOT_ICON,
    &ELIMINATION_ICON,
    &ELLIPSIS_VERTICAL_ICON,
    &ERASER_ICON,
    &EXCLAMATION_TRIANGLE_ICON,
    &EXPIRED_ICON,
    &EXPLOSION_ICON,
    &FILE_CORRUPTED_ICON,
    &FLAG_ICON,
    &FLASHBANG_ASSIST_ICON,
    &FOCUS_ICON,
    &FOLDER_ICON,
    &HEADSHOT_ICON,
    &HOSTAGE_RESCUED_ICON,
    &JUMP_ICON,
    &LEFT_ARROW_ICON,
    &MAP_ICON,
    &MAXIMIZE_ICON,
    &MINIMIZE_ICON,
    &NOSCOPE_ICON,
    &PAUSE_ICON,
    &PENCIL_ICON,
    &PENDING_ICON,
    &PENETRATE_ICON,
    &PLAY_CIRCLE_ICON,
    &PLAY_ICON,
    &PLAYER_ICON,
    &QUESTION_ICON,
    &REVENGE_ICON,
    &RIGHT_ARROW_ICON,
    &SHIELD_ICON,
    &SOUND_CROSS,
    &SOUND_ICON,
    &STAR_ICON,
    &STEP_BACKWARD_ICON,
    &STEP_FORWARD_ICON,
    &SYNC_ICON,
    &TAG_ICON,
    &TEAM_ICON,
    &TERRORIST_ICON,
    &THROUGH_SMOKE_KILL_ICON,
    &TIMES_CIRCLE,
    &UPDATE_ICON,
    &USER_ICON,
    &VIDEO_ICON,
    &AK47_ICON,
    &AUG_ICON,
    &AWP_ICON,
    &BIZON_ICON,
    &BOMB_ICON,
    &CZ75A_ICON,
    &DEAGLE_ICON,
    &DECOY_ICON,
    &DEFUSER_ICON,
    &DUAL_ELITE_ICON,
    &FAMAS_ICON,
    &FIVE_SEVEN_ICON,
    &FLASHBANG_ICON,
    &G3SG1_ICON,
    &GALILAR_ICON,
    &GLOCK_ICON,
    &HE_GRENADE_ICON,
    &HELMET_ICON,
    &INCENDIARY_GRENADE_ICON,
    &KEVLAR_ICON,
    &KNIFE_ICON,
    &M249_ICON,
    &M4A1_ICON,
    &M4A4_ICON,
    &MAC10_ICON,
    &MAG7_ICON,
    &MOLOTOV_ICON,
    &MP5SD_ICON,
    &MP7_ICON,
    &MP9_ICON,
    &NEGEV_ICON,
    &NOVA_ICON,
    &P2000_ICON,
    &P250_ICON,
    &P90_ICON,
    &REVOLVER_ICON,
    &SAWED_OFF_ICON,
    &SCAR20_ICON,
    &SG553_ICON,
    &SMOKE_GRENADE_ICON,
    &SSG08_ICON,
    &TEC9_ICON,
    &UMP45_ICON,
    &USPS_ICON,
    &WORLD_ICON,
    &XM1014_ICON,
    &ZEUS_ICON,
];

/// Composite non-SVG wrapper icon components in shard `ui_rest_part_8`.
pub const COMPOSITE_COMPONENTS: &[&CompositeIconDescriptor] = &[
    &ROUND_END_REASON_ICON_COMPONENT,
];

/// Looks up an SVG icon by exact slug (`"weapons/ak47-icon"`), basename (`"ak47-icon"`),
/// exported React component name (`"AK47Icon"`), weapon short name (`"ak47"`),
/// or exact upstream manifest path.
pub fn lookup_icon(identifier: &str) -> Option<&'static IconDescriptor> {
    let trimmed = identifier.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(icon) = ALL_ICONS.iter().copied().find(|icon| {
        icon.name == trimmed
            || icon.component_name == trimmed
            || icon.source_path == trimmed
    }) {
        return Some(icon);
    }
    let normalized = trimmed.replace('\\', "/").to_ascii_lowercase();
    let normalized = normalized.strip_suffix(".tsx").unwrap_or(&normalized);
    ALL_ICONS.iter().copied().find(|icon| {
        let name_lc = icon.name.to_ascii_lowercase();
        let base_lc = name_lc.rsplit('/').next().unwrap_or(&name_lc);
        let stem_lc = base_lc.strip_suffix("-icon").unwrap_or(base_lc);
        name_lc == normalized
            || base_lc == normalized
            || stem_lc == normalized
            || icon.component_name.eq_ignore_ascii_case(trimmed)
            || icon.source_path.eq_ignore_ascii_case(trimmed)
    })
}

/// Looks up a weapon icon specifically under `ui/icons/weapons/`.
pub fn lookup_weapon_icon(weapon_identifier: &str) -> Option<&'static IconDescriptor> {
    let trimmed = weapon_identifier.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = trimmed.replace('\\', "/").to_ascii_lowercase();
    let normalized = normalized.strip_suffix(".tsx").unwrap_or(&normalized);
    let normalized = normalized.strip_prefix("weapons/").unwrap_or(normalized);
    WEAPON_ICONS.iter().copied().find(|icon| {
        let base_lc = icon
            .name
            .rsplit('/')
            .next()
            .unwrap_or(icon.name)
            .to_ascii_lowercase();
        let stem_lc = base_lc.strip_suffix("-icon").unwrap_or(&base_lc);
        base_lc == normalized
            || stem_lc == normalized
            || icon.component_name.eq_ignore_ascii_case(trimmed)
            || icon.source_path.eq_ignore_ascii_case(trimmed)
    })
}

/// Looks up an SVG icon strictly by its exact upstream manifest path.
pub fn lookup_icon_by_source_path(source_path: &str) -> Option<&'static IconDescriptor> {
    ALL_ICONS
        .iter()
        .copied()
        .find(|icon| icon.source_path == source_path)
}

/// Returns true if `source_path` matches either a registered SVG icon or composite component.
pub fn is_known_source_path(source_path: &str) -> bool {
    lookup_icon_by_source_path(source_path).is_some()
        || COMPOSITE_COMPONENTS
            .iter()
            .any(|comp| comp.source_path == source_path)
}

/// Returns all SVG icon descriptors matching the requested category.
pub fn icons_by_category(category: IconCategory) -> Vec<&'static IconDescriptor> {
    match category {
        IconCategory::General => GENERAL_ICONS.to_vec(),
        IconCategory::Weapon => WEAPON_ICONS.to_vec(),
        IconCategory::Composite => Vec::new(),
    }
}

/// Looks up an icon and renders its SVG markup using `props`.
pub fn render_icon_svg(identifier: &str, props: &SvgProps) -> Result<String, SvgIconError> {
    let icon = lookup_icon(identifier)
        .ok_or_else(|| SvgIconError::UnknownIcon(identifier.to_owned()))?;
    Ok(icon.render_svg(props))
}

/// Builds a timestamped snapshot summary of the icon registry.
pub fn registry_snapshot() -> IconRegistrySnapshot {
    IconRegistrySnapshot {
        svg_icon_count: ALL_ICONS.len(),
        general_icon_count: GENERAL_ICONS.len(),
        weapon_icon_count: WEAPON_ICONS.len(),
        composite_count: COMPOSITE_COMPONENTS.len(),
        total_source_files: ALL_ICONS.len() + COMPOSITE_COMPONENTS.len(),
        generated_at: Utc::now(),
    }
}

/// Serializes the full registry manifest (all 112 SVG icons + 1 composite component) to JSON.
pub fn registry_manifest_json() -> serde_json::Value {
    let svg_icons: Vec<serde_json::Value> = ALL_ICONS
        .iter()
        .map(|icon| icon.to_descriptor_json())
        .collect();
    let composites: Vec<serde_json::Value> = COMPOSITE_COMPONENTS
        .iter()
        .map(|comp| {
            serde_json::json!({
                "name": comp.name,
                "component_name": comp.component_name,
                "source_path": comp.source_path,
                "category": comp.category,
                "delegated_icons": comp.delegated_icons,
            })
        })
        .collect();
    serde_json::json!({
        "shard": "ui_rest_part_8",
        "svg_icon_count": ALL_ICONS.len(),
        "general_icon_count": GENERAL_ICONS.len(),
        "weapon_icon_count": WEAPON_ICONS.len(),
        "composite_count": COMPOSITE_COMPONENTS.len(),
        "total_source_files": ALL_ICONS.len() + COMPOSITE_COMPONENTS.len(),
        "icons": svg_icons,
        "composites": composites,
    })
}
