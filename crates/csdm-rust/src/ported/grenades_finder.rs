// Ported from: rust-candidate/ported/native-grenades-finder.tsx

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::radar::{CalibratedMap, get_scaled_coordinate_x, get_scaled_coordinate_y};
use super::types::{
    CsThrowBackUtilityDetail, FinderThrow, RecordedRound, UtilityEventSummaryRecord,
};

pub fn grenade_finder_label(utility_type: &str) -> &str {
    match utility_type {
        "smoke" => "Smoke",
        "flash" => "Flashbang",
        "he" => "HE grenade",
        "molotov" => "Molotov",
        "incendiary" => "Incendiary",
        "decoy" => "Decoy",
        other => other,
    }
}

pub fn grenade_finder_color(utility_type: &str) -> &'static str {
    match utility_type {
        "smoke" => "#d4d4d4",
        "flash" => "#fde047",
        "he" => "#fb923c",
        "molotov" => "#f97316",
        "incendiary" => "#f59e0b",
        "decoy" => "#60a5fa",
        _ => "#b3b3b3",
    }
}

/// Returns finite trajectory samples if at least 2 points are recorded (`pathFor`).
pub fn finite_trajectory_points(event: &FinderThrow) -> Vec<[f64; 4]> {
    if event.trajectory.len() < 2 {
        return Vec::new();
    }
    event
        .trajectory
        .iter()
        .copied()
        .filter(|pt| pt.iter().all(|v| v.is_finite()))
        .collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeFinderFilter {
    pub search: String,
    pub utility_type: Option<String>,
    pub round: Option<i32>,
    pub side: Option<String>,
    pub player: Option<String>,
    pub favorites_only: bool,
    pub tag: Option<String>,
    pub collection_id: Option<i64>,
}

impl GrenadeFinderFilter {
    pub fn secondary_filter_count(&self) -> usize {
        usize::from(self.player.is_some())
            + usize::from(self.tag.is_some())
            + usize::from(self.collection_id.is_some())
            + usize::from(self.favorites_only)
    }
}

/// Full multi-facet Grenade Finder query matching `native-grenades-finder.tsx`.
pub fn filter_finder_throws<'a>(
    throws: &'a [FinderThrow],
    filter: &GrenadeFinderFilter,
    event_meta: &HashMap<i64, UtilityEventSummaryRecord>,
    collection_event_ids: Option<&HashSet<i64>>,
    active_detail: Option<&CsThrowBackUtilityDetail>,
) -> Vec<&'a FinderThrow> {
    let needle = filter.search.to_lowercase();
    throws
        .iter()
        .filter(|ev| {
            if filter
                .utility_type
                .as_deref()
                .is_some_and(|t| ev.utility_type != t)
            {
                return false;
            }
            if filter.round.is_some_and(|rn| ev.round_number != rn) {
                return false;
            }
            if filter.side.as_deref().is_some_and(|s| ev.thrower_side != s) {
                return false;
            }
            if filter
                .player
                .as_deref()
                .is_some_and(|p| ev.thrower_name != p)
            {
                return false;
            }
            let meta = event_meta.get(&ev.id);
            if filter.favorites_only && !meta.is_some_and(|m| m.favorite) {
                return false;
            }
            if let Some(ref tag) = filter.tag
                && !meta.is_some_and(|m| m.tags.iter().any(|t| t == tag))
            {
                return false;
            }
            if let Some(col_ids) = collection_event_ids
                && !col_ids.contains(&ev.id)
            {
                return false;
            }
            if needle.is_empty() {
                return true;
            }
            let callouts = match active_detail {
                Some(d) if d.summary.id == ev.id => format!(
                    "{} {}",
                    d.throw_callout_name.as_deref().unwrap_or(""),
                    d.landing_callout_name.as_deref().unwrap_or("")
                ),
                _ => String::new(),
            };
            let tag_names = meta
                .map(|m| m.tags.join(" "))
                .unwrap_or_default();
            format!(
                "{} {} {} {} {}",
                ev.thrower_name, ev.utility_type, ev.round_number, tag_names, callouts
            )
            .to_lowercase()
            .contains(&needle)
        })
        .collect()
}

/// Auto-fit SVG viewport calculation for a selected grenade trajectory on 1024x1024 radar space.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GrenadeFinderViewport {
    pub fit_zoom: f64,
    pub zoom: f64,
    pub view_size: f64,
    pub view_x: f64,
    pub view_y: f64,
}

pub fn compute_grenade_viewport(
    map: &CalibratedMap,
    selected_path: &[[f64; 4]],
    manual_zoom: Option<f64>,
) -> GrenadeFinderViewport {
    let pixels: Vec<(f64, f64)> = selected_path
        .iter()
        .map(|pt| {
            (
                get_scaled_coordinate_x(map, 1024.0, pt[1]),
                get_scaled_coordinate_y(map, 1024.0, pt[2]),
            )
        })
        .collect();

    let extent = if pixels.len() >= 2 {
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for (px, py) in pixels {
            min_x = min_x.min(px);
            max_x = max_x.max(px);
            min_y = min_y.min(py);
            max_y = max_y.max(py);
        }
        Some((min_x, max_x, min_y, max_y))
    } else {
        None
    };

    let fit_zoom = match extent {
        Some((min_x, max_x, min_y, max_y)) => {
            let span = (max_x - min_x).max(max_y - min_y).max(180.0);
            (640.0 / span).clamp(1.0, 3.5)
        }
        None => 1.0,
    };

    let zoom = manual_zoom.unwrap_or(fit_zoom);
    let view_size = 1024.0 / zoom;
    let (center_x, center_y) = match extent {
        Some((min_x, max_x, min_y, max_y)) if (zoom - 1.0).abs() > f64::EPSILON => {
            ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0)
        }
        _ => (512.0, 512.0),
    };
    let view_x = (center_x - view_size / 2.0).clamp(0.0, 1024.0 - view_size);
    let view_y = (center_y - view_size / 2.0).clamp(0.0, 1024.0 - view_size);

    GrenadeFinderViewport {
        fit_zoom,
        zoom,
        view_size,
        view_x,
        view_y,
    }
}

pub fn zoom_in(current_zoom: f64) -> f64 {
    (current_zoom * 1.4).min(4.0)
}

pub fn zoom_out(current_zoom: f64) -> f64 {
    (current_zoom / 1.4).max(1.0)
}

pub fn can_seek_throw_in_viewer(throw: &FinderThrow, round: Option<&RecordedRound>) -> bool {
    let Some(round) = round else {
        return false;
    };
    match (round.start_tick, round.end_tick) {
        (Some(start), Some(end)) => throw.throw_tick >= start && throw.throw_tick <= end,
        _ => false,
    }
}

pub fn validate_lineup_hold_ms(lineup_hold_ms: u32) -> Result<u32, &'static str> {
    if (250..=5000).contains(&lineup_hold_ms) {
        Ok(lineup_hold_ms)
    } else {
        Err("Choose a lineup pause between 250 and 5000 ms.")
    }
}

pub fn compute_throw_speed(detail: &CsThrowBackUtilityDetail) -> Option<f64> {
    let (Some(vx), Some(vy), Some(vz)) = (detail.throw_vel_x, detail.throw_vel_y, detail.throw_vel_z)
    else {
        return None;
    };
    Some((vx * vx + vy * vy + vz * vz).sqrt())
}

pub fn format_throw_stance(detail: &CsThrowBackUtilityDetail) -> Option<String> {
    if detail.throw_is_ducking.is_none() && detail.throw_is_airborne.is_none() {
        return None;
    }
    let crouch = if detail.throw_is_ducking == Some(true) {
        "Crouched"
    } else {
        "Standing"
    };
    let air = if detail.throw_is_airborne == Some(true) {
        "Jump-throw"
    } else {
        "Grounded"
    };
    Some(format!("{crouch} · {air}"))
}
