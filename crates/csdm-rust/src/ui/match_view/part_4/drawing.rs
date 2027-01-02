//! 2D viewer drawing math, color helpers, asset data URIs, drawable canvas state machine,
//! bomb damage pixel painting / shockwave bands, and render-command builders.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/degrees-to-radians.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/get-bomb-image.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/get-grenade-color.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-bomb-damage.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-bombs.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-chickens.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-deaths.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-grenades.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-hostages.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-infernos.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-map-radar.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-players.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-draw-shots.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/drawing/use-drawable-canvas.ts

use super::bomb_damage::{
    estimate_bomb_damage, find_bomb_site_index_for_plant, get_bomb_damage_band,
    get_legacy_lethal_distance, to_rgba, DecodedMapBombDamage, DecodedMapBombDamageLayer,
    BOMB_DAMAGE_BANDS, BOMB_DAMAGE_FALLOFF_DISTANCE, BOMB_DAMAGE_LETHAL_BAND, LEGACY_BOMB_RADIUS,
};
use super::timelines::{
    build_player_id, find_last_position_at_or_before_tick, find_timeline_index_at_tick,
};
use super::types::{
    get_team_color, BombDefuseStart, BombDefused, BombExploded, BombPlantStart, BombPlanted,
    ChickenTimeline, DecoyStart, FlashbangExplode, GrenadeName, GrenadeTimeline, HeGrenadeExplode,
    HostagePickUpStart, HostagePickedUp, HostageState, HostageTimeline, InfernoTimeline,
    InteractiveCanvasTransform, Kill, MapBombDamageGrid, MapInfo, PlayerPosition, RadarLevel,
    Shot, SmokeStart, TeamNumber, Vec2, Vec3, BOMB_PLANT_DURATION_SECONDS,
    DEFUSE_DURATION_NO_KIT_SECONDS, DEFUSE_DURATION_WITH_KIT_SECONDS,
    HOSTAGE_UNTIE_NO_KIT_SECONDS, HOSTAGE_UNTIE_WITH_KIT_SECONDS, MAX_FLASH_DURATION_SECONDS,
    WEAPON_NAME_KNIFE,
};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

// ---------------------------------------------------------------------------
// degrees-to-radians.ts / get-bomb-image.ts / get-grenade-color.ts
// ---------------------------------------------------------------------------

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * (PI / 180.0)
}

pub const BOMB_ICON_DATA_URI: &str = "data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHhtbDpzcGFjZT0icHJlc2VydmUiIHZpZXdCb3g9IjAgMCAzMiAzMiIgZmlsbD0iI2Q3MzczZiI+CiAgPGc+CiAgICA8cGF0aAogICAgICBkPSJNMjkuNTM5IDYuMDU0Yy0uNDEtMi45NTktMS45NjYtNC4xNzItMi44MS00LjYxOC0uNTQ4LS4yOTEtMi4xNzItLjczMy0zLjYxMy0uNzMzLTIuMDYyIDAtMy43My4zMTMtNC4wODMuNDEtMS4zMDkuMzU2LTEuODc0LjgyMS0xLjkxNiAxLjI5NS0uMDUuNTU1LS4wMTQuNzE1LS4wMTQuNzE1bC42MjEuMDExYzAtLjg0Ni4yNTItLjk2NC42MzUtMS4xMjIuNjQ5LS4yNjkgMS4zODgtLjU5NSA0LjIwMy0uNjc1IDIuOTczLS4wODMgNC4xNjEuNjUxIDQuNzg0IDEuMzEgMS42MzkgMS43MyAxLjc1NSAzLjQ5OSAxLjgzNyA5LjE1OC4wNzkgNS40NDQtLjQwOCA2LjY4NC0uNjg4IDcuNjEtLjMwOSAxLjAyNi0uOTE1IDEuNjg4LTEuODkgMS43ODUtLjM2OC4wMzctLjk2OC4wMzEtMS41MDcuMDE0VjUuMjIyYS45NTEuOTUxIDAgMCAwLS45NTEtLjk1MWgtNi4zNjR2LS43NTRhLjIwOC4yMDggMCAwIDAtLjIwOC0uMjA4aC0uMzk4YS4yMDguMjA4IDAgMCAwLS4yMDguMjA4di43NTRINi4yNjZhLjk1MS45NTEgMCAwIDAtLjk1MS45NTF2NC45MTZoLS43OTRhLjQ3Ny40NzcgMCAwIDAtLjQ3Ni40Nzd2Ni4zNjJjMCAuMjY0LjIxMy40NzYuNDc2LjQ3NmguNzk0djEyLjU0OWMwIC41MjUuNDI2Ljk1MS45NTEuOTUxaDE3Ljg4MWEuOTUxLjk1MSAwIDAgMCAuOTUxLS45NTF2LTguMDQ5aDEuMTVjMS4zNjEgMCAxLjkzLS42NTEgMi4zNTktMS4yMzMuNTQtLjczMyAxLjAyMS0yLjUxOSAxLjEzLTQuMzk2LjIwMS0zLjQ1My4wNTctOC40MjItLjE5OC0xMC4yN3pNMTkuMTEyIDI2Ljc4OUg4LjgwNFYxNC41NzhoMTAuMzA4djEyLjIxMXptMi44MTUtMTUuOTM3SDguODA0VjYuODg3aDEzLjEyM3YzLjk2NXoiCiAgICAvPgogICAgPHBhdGgKICAgICAgZD0iTTExLjgwNCAxNy4xNTVhLjE1OC4xNTggMCAwIDEtLjE1OC4xNThoLTEuMzg4YS4xNTguMTU4IDAgMCAxLS4xNTktLjE1OHYtMS4wNTFjMC0uMDg4LjA3MS0uMTU4LjE1OS0uMTU4aDEuMzg4Yy4wODcgMCAuMTU4LjA3LjE1OC4xNTh2MS4wNTF6TTE0LjU3OSAxNy4xNTVhLjE1OC4xNTggMCAwIDEtLjE1OS4xNThoLTEuMzg4YS4xNTkuMTU5IDAgMCAxLS4xNTktLjE1OHYtMS4wNTFjMC0uMDg4LjA3Mi0uMTU4LjE1OS0uMTU4aDEuMzg4Yy4wODcgMCAuMTU5LjA3LjE1OS4xNTh2MS4wNTF6TTE3LjM1NCAxNy4xNTVhLjE1OC4xNTggMCAwIDEtLjE1OC4xNThoLTEuMzg4YS4xNTguMTU4IDAgMCAxLS4xNTgtLjE1OHYtMS4wNTFjMC0uMDg4LjA3LS4xNTguMTU4LS4xNThoMS4zODhjLjA4NyAwIC4xNTguMDcuMTU4LjE1OHYxLjA1MXpNMTEuODA0IDE5Ljc3MmEuMTU4LjE1OCAwIDAgMS0uMTU4LjE1OGgtMS4zODhhLjE1OC4xNTggMCAwIDEtLjE1OS0uMTU4di0xLjA1MWMwLS4wODguMDcxLS4xNTguMTU5LS4xNThoMS4zODhjLjA4NyAwIC4xNTguMDcuMTU4LjE1OHYxLjA1MXpNMTQuNTc5IDE5Ljc3MmEuMTU4LjE1OCAwIDAgMS0uMTU5LjE1OGgtMS4zODhhLjE1OS4xNTkgMCAwIDEtLjE1OS0uMTU4di0xLjA1MWMwLS4wODguMDcyLS4xNTguMTU5LS4xNThoMS4zODhjLjA4NyAwIC4xNTkuMDcuMTU5LjE1OHYxLjA1MXpNMTcuMzU0IDE5Ljc3MmEuMTU4LjE1OCAwIDAgMS0uMTU4LjE1OGgtMS4zODhhLjE1OC4xNTggMCAwIDEtLjE1OC0uMTU4di0xLjA1MWMwLS4wODguMDctLjE1OC4xNTgtLjE1OGgxLjM4OGMuMDg3IDAgLjE1OC4wNy4xNTguMTU4djEuMDUxek0xMS44MDQgMjIuMzg4YzAgLjA4OS0uMDcxLjE2LS4xNTguMTZoLTEuMzg4YS4xNTkuMTU5IDAgMCAxLS4xNTktLjE2di0xLjA0OWMwLS4wODkuMDcxLS4xNi4xNTktLjE2aDEuMzg4Yy4wODcgMCAuMTU4LjA3MS4xNTguMTZ2MS4wNDl6TTE0LjU3OSAyMi4zODhjMCAuMDg5LS4wNzEuMTYtLjE1OS4xNmgtMS4zODhhLjE2LjE2IDAgMCAxLS4xNTktLjE2di0xLjA0OWEuMTYuMTYgMCAwIDEgLjE1OS0uMTZoMS4zODhhLjE2LjE2IDAgMCAxIC4xNTkuMTZ2MS4wNDl6TTE3LjM1NCAyMi4zODhjMCAuMDg5LS4wNzEuMTYtLjE1OC4xNmgtMS4zODhhLjE1OS4xNTkgMCAwIDEtLjE1OC0uMTZ2LTEuMDQ5YzAtLjA4OS4wNy0uMTYuMTU4LS4xNmgxLjM4OGMuMDg3IDAgLjE1OC4wNzEuMTU4LjE2djEuMDQ5ek0xMS44MDQgMjUuMDA2YS4xNTguMTU4IDAgMCAxLS4xNTguMTU4aC0xLjM4OGEuMTU5LjE1OSAwIDAgMS0uMTU5LS4xNTh2LTEuMDUyYzAtLjA4Ny4wNzEtLjE1OC4xNTktLjE1OGgxLjM4OGMuMDg3IDAgLjE1OC4wNzEuMTU4LjE1OHYxLjA1MnpNMTQuNTc5IDI1LjAwNmEuMTU5LjE1OSAwIDAgMS0uMTU5LjE1OGgtMS4zODhhLjE2LjE2IDAgMCAxLS4xNTktLjE1OHYtMS4wNTJhLjE2LjE2IDAgMCAxIC4xNTktLjE1OGgxLjM4OGEuMTYuMTYgMCAwIDEgLjE1OS4xNTh2MS4wNTJ6TTE3LjM1NCAyNS4wMDZhLjE1OC4xNTggMCAwIDEtLjE1OC4xNThoLTEuMzg4YS4xNTguMTU4IDAgMCAxLS4xNTgtLjE1OHYtMS4wNTJjMC0uMDg3LjA3LS4xNTguMTU4LS4xNThoMS4zODhjLjA4NyAwIC4xNTguMDcxLjE1OC4xNTh2MS4wNTJ6IgogICAgLz4KICA8L2c+Cjwvc3ZnPgo=";

pub const BOMB_EXPLOSION_ICON_DATA_URI: &str = "data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHhtbDpzcGFjZT0icHJlc2VydmUiIHZpZXdCb3g9IjAgMCAzMC4wOTMgMjguOTQzIj4KICA8cGF0aAogICAgZmlsbC1ydWxlPSJldmVub2RkIgogICAgZmlsbD0iI2Q3MzczZiIKICAgIGQ9Im0xMS45NzYgOS45MTcgMS4xMTcgMy44MDktMy40MzMuMzAyIDIuODM4IDIuMzE0LTEuNDE5IDIuNjg4IDIuNjg4LTEuMzQ0LjMgMi45ODggMS45MzktMi41NDEgMi4zODkgMS45NDItLjY3LTIuNjExIDMuMDYxLS45NzEtMi42MTItMS40MTkgMi4wOS0zLjA2NC0zLjIxLjg5Ni0uMjk4LTMuNTgzLTEuODY4IDMuMjg2LTIuOTEyLTIuNjkyem02LjI4MS04LjU1NC42NzQgOC4wOTEgNy4yNDktMi4wMjEtNC43MjIgNi45MSA1LjkwMiAzLjIwNy02LjkxIDIuMTg4IDEuNTE0IDUuOS01LjM5NC00LjM4MS00LjM4MiA1LjcyOS0uNjc0LTYuNzQzLTYuMDY5IDMuMDM1IDMuMjAyLTYuMDY5LTYuNDA3LTUuMjI4IDcuNzU1LS42NzQtMi41MjctOC41OTYgNi41NzUgNi4wNjkgNC4yMTQtNy40MTd6bS0zLjc3OSAxNC4zNzMtLjk3MS0uNzkyIDEuMTcyLS4xLS4zODItMS4zMDMuOTk3LjkyMS42MzYtMS4xMjIuMTAxIDEuMjIzIDEuMDk3LS4zMDYtLjcxMSAxLjA0Ni44OTIuNDgxLTEuMDQ3LjMzNC4yMjkuODkzLS44MTUtLjY2Ni0uNjYyLjg3LS4xMDQtMS4wMi0uOTE3LjQ2LjQ4NS0uOTE5eiIKICAgIGNsaXAtcnVsZT0iZXZlbm9kZCIKICAvPgo8L3N2Zz4K";

pub const CHICKEN_ICON_DATA_URI: &str = "data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHhtbDpzcGFjZT0icHJlc2VydmUiIHZpZXdCb3g9IjAgMCA0OCA0OCI+CiAgPGcgZmlsbD0iI0REMkMwMCIgc3Ryb2tlPSIjREQyQzAwIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiIHN0cm9rZS13aWR0aD0iMiI+CiAgICA8cGF0aCBkPSJtMjYuMDYzIDMyLjA2MyAxIDcuOTM3TTI1IDQwaDJzMyAwIDUgMSIgLz4KICA8L2c+CiAgPGcgc3Ryb2tlPSIjRkYzRDAwIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiIHN0cm9rZS13aWR0aD0iMiI+CiAgICA8cGF0aCBmaWxsPSJub25lIiBkPSJtMjQuMDYzIDMzIDEgNy45MzgiIC8+CiAgICA8cGF0aCBmaWxsPSIjREQyQzAwIiBkPSJNMjMgNDFoMnMzIDAgNSAxIiAvPgogIDwvZz4KICA8cGF0aAogICAgZmlsbD0iI2I4ODE1MSIKICAgIGQ9Ik0zNi45OSAxNi4yNzdjLS43NzMtMS4yMjQuNDUxLTEuMjI0IDEuNDgyLTMuMjg1TDM0LjkyOSA3QzI5Ljc3NCA3IDI4LjAzMSAxNC45MzggMjcgMTdjLTQuMTI0IDAtMTEgNC0xMSA0LTIuMDYyIDAtNC40Mi02LjA0MS01LjcwOC02Ljc1IDAgMC0yLjYzNSA0LjE3My0zLjU0MiAxMC41LjcxOS40OTMgMS41OCAxLjAyNSAyLjYzNiAxLjQ0QzEyLjkwNyAzNC4zNDUgMjAuOTcxIDM3IDI1LjY1IDM3YzUuMTU0IDAgNy4zNS0zIDcuMzUtM3MxMS4yMDYtMy4yOTEgMy45OS0xNy43MjN6IgogIC8+CiAgPGNpcmNsZSBjeD0iOS41IiBjeT0iMTUuNSIgcj0iMS41IiBmaWxsPSIjZTBhYjc5IiAvPgogIDxjaXJjbGUgY3g9IjcuNTQ2IiBjeT0iMjAuNSIgcj0iMS41IiBmaWxsPSIjZTBhYjc5IiAvPgogIDxjaXJjbGUgY3g9IjcuNSIgY3k9IjIzLjUiIHI9IjEuNSIgZmlsbD0iI2UwYWI3OSIgLz4KICA8Y2lyY2xlIGN4PSI4IiBjeT0iMTcuNjY2IiByPSIxLjUiIGZpbGw9IiNlMGFiNzkiIC8+CiAgPHBhdGgKICAgIGZpbGw9IiNlMGFiNzkiCiAgICBkPSJNMjkuMDM5IDEyLjI2N2MtLjk0MSAxLjk0NS0xLjU1MSAzLjg4Mi0xLjk3NyA0LjczM0MyMy4wNjMgMTcgMTYgMjEgMTYgMjFjMiAyIDUuMDYzIDIgNS4wNjMgMlMxOS41MDYgMjQuOTU5IDE2IDI2YzIgMSA1IDEgNSAxcy0xIDItNCAzYzIgMSA1LjQ4NC44ODQgNy41NTYuMDQzIDgtMy4yNSA3LjUtMTAuOTk3IDcuNS0xMC45OTctLjIyNC0yLjcwMi0xLjY4My02LjAwNy0zLjAxNy02Ljc3OXoiCiAgLz4KICA8ZyBmaWxsPSIjRkYzRDAwIj4KICAgIDxwYXRoIGQ9Ik0zNC4wNjMgNy41YzAtLjgyOCAxLTMuNSAxLjUtMy41czEuNSAyLjY3MiAxLjUgMy41YTEuNSAxLjUgMCAwIDEtMyAweiIgLz4KICAgIDxwYXRoCiAgICAgIGQ9Ik0zNS4yMjQgNi40NjdjLjM3My0uNzM4IDIuNDctMi42NzQgMi45MTUtMi40NDkuNDQ3LjIyNi4xMzcgMy4wNjEtLjIzNiAzLjgwMWExLjUwMyAxLjUwMyAwIDAgMS0yLjAxNi42NjQgMS41MDIgMS41MDIgMCAwIDEtLjY2My0yLjAxNnoiCiAgICAvPgogICAgPHBhdGgKICAgICAgZD0iTTMzLjgxMyA4Ljc4OGMtLjQ0Mi0uNjk5LTEuMDI2LTMuNDkyLS42MDQtMy43NnMyLjY5NyAxLjQ1NSAzLjEzOSAyLjE1NWExLjQ5OSAxLjQ5OSAwIDAgMS0uNDY0IDIuMDY5Yy0uNy40NDQtMS42MjcuMjM1LTIuMDcxLS40NjR6IgogICAgLz4KICAgIDxwYXRoIGQ9Ik0zNy4yNDggNi4wOTVjLjc3NS0uMjkxIDMuNjI5LS4yOTMgMy44MDUuMTc1LjE3Ni40NjktMS45NzUgMi4zNDQtMi43NTEgMi42MzRhMS41IDEuNSAwIDAgMS0xLjA1NC0yLjgwOXoiIC8+CiAgICA8cGF0aAogICAgICBkPSJNMzguNzkxIDguMDE4Yy44MTguMTI1IDMuMzA3IDEuNTE5IDMuMjMyIDIuMDEzLS4wNzYuNDk0LTIuODY5IDEuMDc4LTMuNjg4Ljk1MmExLjUgMS41IDAgMSAxIC40NTYtMi45NjV6TTM5LjA2MyAxNC41YTIuNSAyLjUgMCAwIDEtNC45NzkuMzMyYy4wMTMtLjAyNCAyLjU2Mi4wMDIgMi45NzktMS44MzIgMCAwIC45MDUtLjU4NC44OTctLjU3M2EyLjQ5OSAyLjQ5OSAwIDAgMSAxLjEwMyAyLjA3M3oiCiAgICAvPgogIDwvZz4KICA8ZyBmaWxsPSIjYjg4MTUxIj4KICAgIDxjaXJjbGUgY3g9IjM1LjA2MyIgY3k9IjExIiByPSI0IiAvPgogICAgPHBhdGggZD0iTTM1LjA2MyA3QzMwIDcgMjggMTQgMjcuMDYzIDE3bDMtMiAxLjUgMi4zMTMgMi41OTQtMi40NjlMMzUuMDYzIDd6IiAvPgogIDwvZz4KICA8Y2lyY2xlIGN4PSIzNi4wNjMiIGN5PSIxMSIgcj0iMSIgLz4KICA8cGF0aCBmaWxsPSIjRkZDMTA3IiBkPSJtMzkuMDYzIDExLTIgMiAyIDFzMi0xIDQgMGMtMS0zLTQtMy00LTN6IiAvPgo8L3N2Zz4K";

pub const fn get_bomb_image_src() -> &'static str {
    BOMB_ICON_DATA_URI
}

pub const fn get_bomb_explosion_image_src() -> &'static str {
    BOMB_EXPLOSION_ICON_DATA_URI
}

pub const fn get_chicken_image_src() -> &'static str {
    CHICKEN_ICON_DATA_URI
}

pub const fn get_grenade_color(grenade_name: GrenadeName) -> &'static str {
    match grenade_name {
        GrenadeName::He => "#268e6c",
        GrenadeName::Smoke => "#737373",
        GrenadeName::Flashbang => "#f9a43f",
        GrenadeName::Incendiary | GrenadeName::Molotov => "#da7b11",
        GrenadeName::Decoy => "#f76d74",
    }
}

// ---------------------------------------------------------------------------
// use-draw-bomb-damage.ts
// ---------------------------------------------------------------------------

pub const SHOCKWAVE_SPEED_UNITS_PER_SECOND: f64 = 3000.0;
pub const SHOCKWAVE_FRONT_WIDTH: f64 = 150.0;
pub const SHOCKWAVE_FRONT_COLOR: [u8; 3] = [255, 255, 255];
pub const MAP_BOMB_DAMAGE_NO_FLOOR: u16 = 0xffff;

pub fn compute_shockwave_front_distance(
    bomb_exploded: Option<&BombExploded>,
    current_tick: i32,
    tickrate: f64,
    max_reach: f64,
) -> f64 {
    let Some(exploded) = bomb_exploded else {
        return f64::INFINITY;
    };
    if exploded.tick > current_tick || tickrate <= 0.0 {
        return f64::INFINITY;
    }
    let seconds_elapsed = (current_tick - exploded.tick) as f64 / tickrate;
    let shockwave_distance = seconds_elapsed * SHOCKWAVE_SPEED_UNITS_PER_SECOND;
    if shockwave_distance < max_reach + SHOCKWAVE_FRONT_WIDTH {
        shockwave_distance
    } else {
        f64::INFINITY
    }
}

pub fn compute_sphere_distances(
    grid: &MapBombDamageGrid,
    layer: &DecodedMapBombDamageLayer,
    bomb: Vec3,
) -> Vec<f32> {
    let mut out = vec![0.0_f32; grid.columns * grid.rows];
    for row in 0..grid.rows {
        let delta_y = grid.origin_y - (row as f64 + 0.5) * grid.cell_size - bomb.y;
        let delta_y_sq = delta_y * delta_y;
        for col in 0..grid.columns {
            let cell = row * grid.columns + col;
            let delta_x = grid.origin_x + (col as f64 + 0.5) * grid.cell_size - bomb.x;
            let delta_z = layer.floor_z[cell] as f64 - bomb.z;
            out[cell] = (delta_x * delta_x + delta_y_sq + delta_z * delta_z).sqrt() as f32;
        }
    }
    out
}

pub fn paint_bomb_damage_layer(
    pixels: &mut [u8],
    layer: &DecodedMapBombDamageLayer,
    site_index: usize,
    lethal_reach: f64,
    sphere_distances: &[f32],
    front_distance: f64,
) {
    let Some(distances) = layer.distances.get(site_index) else {
        return;
    };
    let is_front_expanding = front_distance.is_finite();
    let front_start = front_distance - SHOCKWAVE_FRONT_WIDTH;

    for (cell, &distance) in distances.iter().enumerate() {
        let offset = cell * 4;
        if offset + 3 >= pixels.len() {
            break;
        }
        if distance == MAP_BOMB_DAMAGE_NO_FLOOR {
            pixels[offset + 3] = 0;
            continue;
        }

        let mut is_on_front = false;
        if is_front_expanding {
            let sphere_distance = sphere_distances[cell] as f64;
            if sphere_distance > front_distance {
                pixels[offset + 3] = 0;
                continue;
            }
            is_on_front = sphere_distance > front_start;
        }

        let Some(band) = get_bomb_damage_band(estimate_bomb_damage(distance as f64, lethal_reach))
        else {
            pixels[offset + 3] = 0;
            continue;
        };

        let (color, alpha) = if is_on_front {
            (SHOCKWAVE_FRONT_COLOR, 0.9)
        } else {
            (band.color, band.alpha)
        };
        pixels[offset] = color[0];
        pixels[offset + 1] = color[1];
        pixels[offset + 2] = color[2];
        pixels[offset + 3] = (alpha * 255.0).round() as u8;
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyRingCommand {
    pub x: f64,
    pub y: f64,
    pub inner_radius: f64,
    pub outer_radius: f64,
    pub fill_style: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyBombLevelCommand {
    pub z: f64,
    pub rings: Vec<LegacyRingCommand>,
    pub armored_lethal_circle: Option<(f64, f64, f64, String, [f64; 2])>,
}

pub fn build_legacy_bomb_damage_commands(
    map: &MapInfo,
    bomb_planted: &BombPlanted,
    bomb_exploded: Option<&BombExploded>,
    current_tick: i32,
    tickrate: f64,
    canvas: &InteractiveCanvasTransform,
) -> Vec<LegacyBombLevelCommand> {
    let levels_z = if map.lower_radar_file_path.is_none() {
        vec![map.threshold_z]
    } else {
        vec![map.threshold_z, map.threshold_z - 1.0]
    };
    let armored_lethal_distance = get_legacy_lethal_distance(100.0, true);
    let front_distance =
        compute_shockwave_front_distance(bomb_exploded, current_tick, tickrate, LEGACY_BOMB_RADIUS);

    levels_z
        .into_iter()
        .map(|z| {
            let x = canvas.zoomed_to_radar_x(bomb_planted.x, z);
            let y = canvas.zoomed_to_radar_y(bomb_planted.y, z);
            let units_to_pixels =
                (canvas.zoomed_to_radar_x(bomb_planted.x + LEGACY_BOMB_RADIUS, z) - x)
                    / LEGACY_BOMB_RADIUS;

            let mut rings = Vec::new();
            let mut inner_radius = 0.0;
            for band in BOMB_DAMAGE_BANDS {
                let outer_dist = get_legacy_lethal_distance(band.min_damage as f64, false)
                    .min(LEGACY_BOMB_RADIUS)
                    .min(front_distance);
                let outer_radius = outer_dist * units_to_pixels;
                if outer_radius <= inner_radius {
                    break;
                }
                rings.push(LegacyRingCommand {
                    x,
                    y,
                    inner_radius,
                    outer_radius,
                    fill_style: to_rgba(band.color, band.alpha),
                });
                inner_radius = outer_radius;
            }

            if front_distance.is_finite() {
                let front_outer = front_distance.min(LEGACY_BOMB_RADIUS);
                let front_inner = (front_distance - SHOCKWAVE_FRONT_WIDTH).max(0.0);
                if front_outer > front_inner {
                    rings.push(LegacyRingCommand {
                        x,
                        y,
                        inner_radius: front_inner * units_to_pixels,
                        outer_radius: front_outer * units_to_pixels,
                        fill_style: to_rgba(SHOCKWAVE_FRONT_COLOR, 0.9),
                    });
                }
            }

            let armored_lethal_circle = if front_distance >= armored_lethal_distance {
                Some((
                    x,
                    y,
                    armored_lethal_distance * units_to_pixels,
                    to_rgba(BOMB_DAMAGE_LETHAL_BAND.color, 0.9),
                    [canvas.zoomed_size(8.0), canvas.zoomed_size(6.0)],
                ))
            } else {
                None
            };

            LegacyBombLevelCommand {
                z,
                rings,
                armored_lethal_circle,
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BombDamageDrawPlan {
    Hidden,
    Legacy {
        alpha: f64,
        levels: Vec<LegacyBombLevelCommand>,
    },
    Baked {
        alpha: f64,
        site_index: usize,
        front_distance: f64,
        front_key: String,
        layer_rects: Vec<(RadarLevel, f64, f64, f64, f64)>,
    },
}

#[allow(clippy::too_many_arguments)]
pub fn build_bomb_damage_draw_plan(
    map: &MapInfo,
    is_visible: bool,
    opacity: f64,
    current_tick: i32,
    tickrate: f64,
    bomb_planted: Option<&BombPlanted>,
    bomb_exploded: Option<&BombExploded>,
    bomb_defused: Option<&BombDefused>,
    bomb_damage: Option<&DecodedMapBombDamage>,
    canvas: &InteractiveCanvasTransform,
) -> BombDamageDrawPlan {
    let Some(planted) = bomb_planted else {
        return BombDamageDrawPlan::Hidden;
    };
    if !is_visible || planted.tick > current_tick {
        return BombDamageDrawPlan::Hidden;
    }
    if bomb_defused.is_some_and(|d| d.tick <= current_tick) {
        return BombDamageDrawPlan::Hidden;
    }
    let is_exploded = bomb_exploded.is_some_and(|e| e.tick <= current_tick);
    let alpha = if is_exploded { opacity } else { opacity * 0.5 };

    let Some(data) = bomb_damage else {
        return BombDamageDrawPlan::Legacy {
            alpha,
            levels: build_legacy_bomb_damage_commands(
                map,
                planted,
                bomb_exploded,
                current_tick,
                tickrate,
                canvas,
            ),
        };
    };

    let site_index = find_bomb_site_index_for_plant(&data.sites, planted);
    let Some(site) = data.sites.get(site_index) else {
        return BombDamageDrawPlan::Hidden;
    };
    let front_distance = compute_shockwave_front_distance(
        bomb_exploded,
        current_tick,
        tickrate,
        site.lethal_reach + BOMB_DAMAGE_FALLOFF_DISTANCE,
    );
    let front_key = if front_distance.is_finite() {
        (front_distance.round() as i64).to_string()
    } else {
        "full".to_string()
    };

    let grid = &data.grid;
    let mut layer_rects = Vec::new();
    for layer in &data.layers {
        if layer.level == RadarLevel::Lower && map.lower_radar_file_path.is_none() {
            continue;
        }
        let z = if layer.level == RadarLevel::Lower {
            map.threshold_z - 1.0
        } else {
            map.threshold_z
        };
        let left = canvas.zoomed_to_radar_x(grid.origin_x, z);
        let top = canvas.zoomed_to_radar_y(grid.origin_y, z);
        let right = canvas.zoomed_to_radar_x(grid.origin_x + grid.columns as f64 * grid.cell_size, z);
        let bottom = canvas.zoomed_to_radar_y(grid.origin_y - grid.rows as f64 * grid.cell_size, z);
        layer_rects.push((layer.level, left, top, right - left, bottom - top));
    }

    BombDamageDrawPlan::Baked {
        alpha,
        site_index,
        front_distance,
        front_key,
        layer_rects,
    }
}

// ---------------------------------------------------------------------------
// use-draw-bombs.ts / use-draw-chickens.ts / use-draw-deaths.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageDrawCommand {
    pub src: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub alpha: f64,
}

pub fn build_bomb_draw_command(
    current_tick: i32,
    bomb_planted: Option<&BombPlanted>,
    bomb_defused: Option<&BombDefused>,
    bomb_exploded: Option<&BombExploded>,
    current_players_positions: &[PlayerPosition],
    bomb_carrier_positions: &[PlayerPosition],
    canvas: &InteractiveCanvasTransform,
) -> Option<ImageDrawCommand> {
    if bomb_planted.is_none_or(|p| p.tick > current_tick) {
        if current_players_positions.iter().any(|p| p.has_bomb) {
            return None;
        }
        let last_carrier = find_last_position_at_or_before_tick(bomb_carrier_positions, current_tick)?;
        let zx = canvas.zoomed_to_radar_x(last_carrier.x, last_carrier.z);
        let zy = canvas.zoomed_to_radar_y(last_carrier.y, last_carrier.z);
        let size = canvas.zoomed_size(14.0);
        return Some(ImageDrawCommand {
            src: get_bomb_image_src().to_string(),
            x: zx - size / 2.0,
            y: zy - size / 2.0,
            width: size,
            height: size,
            alpha: 1.0,
        });
    }

    let planted = bomb_planted?;
    let is_defused = bomb_defused.is_some_and(|d| d.tick <= current_tick);
    let is_exploded = bomb_exploded.is_some_and(|e| e.tick <= current_tick);
    let x = canvas.zoomed_to_radar_x(planted.x, planted.z);
    let y = canvas.zoomed_to_radar_y(planted.y, planted.z);
    let size = canvas.zoomed_size(if is_exploded { 60.0 } else { 22.0 });
    Some(ImageDrawCommand {
        src: if is_exploded {
            get_bomb_explosion_image_src()
        } else {
            get_bomb_image_src()
        }
        .to_string(),
        x: x - size / 2.0,
        y: y - size / 2.0,
        width: size,
        height: size,
        alpha: if is_defused { 0.5 } else { 1.0 },
    })
}

pub fn build_chicken_draw_commands(
    chicken_timelines: &[ChickenTimeline],
    current_tick: i32,
    show_chickens: bool,
    canvas: &InteractiveCanvasTransform,
) -> Vec<ImageDrawCommand> {
    if !show_chickens {
        return Vec::new();
    }
    let size = canvas.zoomed_size(20.0);
    let mut cmds = Vec::new();
    for tl in chicken_timelines {
        let Some(index) = find_timeline_index_at_tick(&tl.positions, current_tick, |p| p.tick)
        else {
            continue;
        };
        let pos = &tl.positions[index];
        cmds.push(ImageDrawCommand {
            src: get_chicken_image_src().to_string(),
            x: canvas.zoomed_to_radar_x(pos.x, pos.z) - size / 2.0,
            y: canvas.zoomed_to_radar_y(pos.y, pos.z) - size / 2.0,
            width: size,
            height: size,
            alpha: 1.0,
        });
    }
    cmds
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeathDrawCommand {
    pub x: f64,
    pub y: f64,
    pub side: TeamNumber,
    pub color: String,
}

pub fn build_death_draw_commands(
    kills: &[Kill],
    current_tick: i32,
    show_deaths: bool,
    canvas: &InteractiveCanvasTransform,
) -> Vec<DeathDrawCommand> {
    if !show_deaths {
        return Vec::new();
    }
    kills
        .iter()
        .filter(|kill| kill.tick <= current_tick)
        .map(|kill| DeathDrawCommand {
            x: canvas.zoomed_to_radar_x(kill.victim_x, kill.victim_z),
            y: canvas.zoomed_to_radar_y(kill.victim_y, kill.victim_z),
            side: kill.victim_side,
            color: get_team_color(kill.victim_side).to_string(),
        })
        .collect()
}

// ---------------------------------------------------------------------------
// use-draw-hostages.ts / use-draw-infernos.ts / use-draw-map-radar.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostageDrawCommand {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub state: Option<HostageState>,
    pub stroke_style: String,
    pub fill_style: String,
    pub line_width: f64,
}

pub fn build_hostage_draw_commands(
    hostage_timelines: &[HostageTimeline],
    current_tick: i32,
    canvas: &InteractiveCanvasTransform,
) -> Vec<HostageDrawCommand> {
    let mut cmds = Vec::new();
    for tl in hostage_timelines {
        let Some(pos_idx) = find_timeline_index_at_tick(&tl.positions, current_tick, |p| p.tick)
        else {
            continue;
        };
        let pos = &tl.positions[pos_idx];
        let state = super::types::find_last_index_at_or_before_tick(&tl.states, current_tick, |s| s.tick)
            .map(|idx| tl.states[idx].state);
        let radius = if state == Some(HostageState::BeingCarried) {
            canvas.zoomed_size(4.0)
        } else {
            canvas.zoomed_size(8.0)
        };
        cmds.push(HostageDrawCommand {
            x: canvas.zoomed_to_radar_x(pos.x, pos.z),
            y: canvas.zoomed_to_radar_y(pos.y, pos.z),
            radius,
            state,
            stroke_style: "white".to_string(),
            fill_style: "brown".to_string(),
            line_width: canvas.zoomed_size(1.0),
        });
    }
    cmds
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InfernoDrawCommand {
    pub points: Vec<Vec2>,
    pub line_width: f64,
    pub fill_style: String,
    pub stroke_style: String,
}

pub fn build_inferno_draw_commands(
    inferno_timelines: &[InfernoTimeline],
    current_tick: i32,
    canvas: &InteractiveCanvasTransform,
) -> Vec<InfernoDrawCommand> {
    let line_width = canvas.zoomed_size(1.0);
    let mut cmds = Vec::new();
    for tl in inferno_timelines {
        let Some(idx) = find_timeline_index_at_tick(&tl.convex_hulls, current_tick, |h| h.tick)
        else {
            continue;
        };
        let raw = &tl.convex_hulls[idx].points;
        if raw.len() < 2 || raw.len() % 2 != 0 {
            continue;
        }
        let points = raw
            .chunks_exact(2)
            .map(|pair| Vec2 {
                x: canvas.zoomed_to_radar_x(pair[0], tl.z),
                y: canvas.zoomed_to_radar_y(pair[1], tl.z),
            })
            .collect();
        cmds.push(InfernoDrawCommand {
            points,
            line_width,
            fill_style: "rgba(218, 123, 17, 0.5)".to_string(),
            stroke_style: "#da7b11".to_string(),
        });
    }
    cmds
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadarLayerDrawCommand {
    pub level: RadarLevel,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub alpha: f64,
}

pub fn build_map_radar_draw_commands(
    has_upper_radar: bool,
    has_lower_radar: bool,
    lower_radar_offset_x: f64,
    lower_radar_offset_y: f64,
    lower_radar_opacity: f64,
    canvas: &InteractiveCanvasTransform,
) -> Vec<RadarLayerDrawCommand> {
    let radar_size = canvas.get_scaled_radar_size();
    let x = canvas.zoomed_x(0.0);
    let y = canvas.zoomed_y(0.0);
    let mut cmds = Vec::new();
    if has_lower_radar {
        cmds.push(RadarLayerDrawCommand {
            level: RadarLevel::Lower,
            x: x + canvas.zoomed_size(lower_radar_offset_x),
            y: y + radar_size + canvas.zoomed_size(lower_radar_offset_y),
            size: radar_size,
            alpha: lower_radar_opacity,
        });
    }
    if has_upper_radar {
        cmds.push(RadarLayerDrawCommand {
            level: RadarLevel::Upper,
            x,
            y,
            size: radar_size,
            alpha: 1.0,
        });
    }
    cmds
}

// ---------------------------------------------------------------------------
// use-draw-grenades.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GrenadeDrawCommand {
    SmokeEffect {
        x: f64,
        y: f64,
        radius: f64,
        timer_radius: f64,
        fill_style: String,
        stroke_style: String,
        start_angle: f64,
        end_angle: f64,
    },
    HeExplode {
        x: f64,
        y: f64,
        radius: f64,
        fill_style: String,
    },
    DecoyEffect {
        x: f64,
        y: f64,
        radius: f64,
        fill_style: String,
    },
    FlashbangExplode {
        x: f64,
        y: f64,
        radius: f64,
        fill_style: String,
    },
    Trajectory {
        color: String,
        line_width: f64,
        segments: Vec<(Vec2, Vec2)>,
        head: Vec2,
        head_radius: f64,
    },
}

#[allow(clippy::too_many_arguments)]
pub fn build_grenade_draw_commands(
    current_tick: i32,
    tickrate: f64,
    grenade_timelines: &[GrenadeTimeline],
    smokes_start: &[SmokeStart],
    decoys_start: &[DecoyStart],
    he_grenades_explode: &[HeGrenadeExplode],
    flashbangs_explode: &[FlashbangExplode],
    canvas: &InteractiveCanvasTransform,
) -> Vec<GrenadeDrawCommand> {
    let grenade_circle_size = canvas.zoomed_size(4.0);
    let mut cmds = Vec::new();

    for tl in grenade_timelines {
        let Some(index) = find_timeline_index_at_tick(&tl.positions, current_tick, |p| p.tick)
        else {
            continue;
        };
        let position = &tl.positions[index];

        match tl.grenade_name {
            GrenadeName::Smoke => {
                if let Some(smoke_start) = smokes_start
                    .iter()
                    .find(|s| s.projectile_id == tl.projectile_id && s.tick <= current_tick)
                {
                    let expired_tick = tl.positions.last().map_or(smoke_start.tick, |p| p.tick);
                    let elapsed_s = (current_tick - smoke_start.tick) as f64 / tickrate;
                    let duration_s = ((expired_tick - smoke_start.tick) as f64 / tickrate).max(f64::EPSILON);
                    let percentage = -(elapsed_s / duration_s);
                    let start_angle = -PI / 2.0;
                    cmds.push(GrenadeDrawCommand::SmokeEffect {
                        x: canvas.zoomed_to_radar_x(smoke_start.x, smoke_start.z),
                        y: canvas.zoomed_to_radar_y(smoke_start.y, smoke_start.z),
                        radius: canvas.zoomed_size(26.0),
                        timer_radius: canvas.zoomed_size(8.0),
                        fill_style: format!("{}7f", get_grenade_color(GrenadeName::Smoke)),
                        stroke_style: format!("{}7f", get_team_color(smoke_start.thrower_side)),
                        start_angle,
                        end_angle: start_angle + PI * 2.0 * percentage,
                    });
                    continue;
                }
            }
            GrenadeName::He => {
                if let Some(he) = he_grenades_explode
                    .iter()
                    .find(|h| h.projectile_id == tl.projectile_id && h.tick <= current_tick)
                {
                    let seconds_elapsed = (current_tick - he.tick) as f64 / tickrate;
                    if seconds_elapsed <= 1.0 {
                        let scale = 1.0 - seconds_elapsed;
                        cmds.push(GrenadeDrawCommand::HeExplode {
                            x: canvas.zoomed_to_radar_x(he.x, he.z),
                            y: canvas.zoomed_to_radar_y(he.y, he.z),
                            radius: canvas.zoomed_size(20.0 * scale),
                            fill_style: get_grenade_color(GrenadeName::He).to_string(),
                        });
                    }
                    continue;
                }
            }
            GrenadeName::Decoy => {
                if decoys_start
                    .iter()
                    .any(|d| d.projectile_id == tl.projectile_id && d.tick <= current_tick)
                {
                    cmds.push(GrenadeDrawCommand::DecoyEffect {
                        x: canvas.zoomed_to_radar_x(position.x, position.z),
                        y: canvas.zoomed_to_radar_y(position.y, position.z),
                        radius: grenade_circle_size,
                        fill_style: get_grenade_color(GrenadeName::Decoy).to_string(),
                    });
                    continue;
                }
            }
            _ => {}
        }

        let mut segments = Vec::with_capacity(index);
        for i in 0..index {
            let a = &tl.positions[i];
            let b = &tl.positions[i + 1];
            segments.push((
                Vec2 {
                    x: canvas.zoomed_to_radar_x(a.x, a.z),
                    y: canvas.zoomed_to_radar_y(a.y, a.z),
                },
                Vec2 {
                    x: canvas.zoomed_to_radar_x(b.x, b.z),
                    y: canvas.zoomed_to_radar_y(b.y, b.z),
                },
            ));
        }

        cmds.push(GrenadeDrawCommand::Trajectory {
            color: get_grenade_color(tl.grenade_name).to_string(),
            line_width: canvas.zoomed_size(1.0),
            segments,
            head: Vec2 {
                x: canvas.zoomed_to_radar_x(position.x, position.z),
                y: canvas.zoomed_to_radar_y(position.y, position.z),
            },
            head_radius: grenade_circle_size,
        });
    }

    for flash in flashbangs_explode.iter().filter(|f| f.tick <= current_tick) {
        let elapsed_s = (current_tick - flash.tick) as f64 / tickrate;
        if elapsed_s > 1.0 {
            continue;
        }
        let scale = 1.0 - elapsed_s;
        cmds.push(GrenadeDrawCommand::FlashbangExplode {
            x: canvas.zoomed_to_radar_x(flash.x, flash.z),
            y: canvas.zoomed_to_radar_y(flash.y, flash.z),
            radius: canvas.zoomed_size(20.0 * scale),
            fill_style: get_grenade_color(GrenadeName::Flashbang).to_string(),
        });
    }

    cmds
}

// ---------------------------------------------------------------------------
// use-draw-players.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDrawCommand {
    pub player_id: String,
    pub player_name: String,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub stroke_color: String,
    pub fill_color: String,
    pub is_focused: bool,
    pub health_arc_end_angle: Option<f64>,
    pub aim_angle_rad: f64,
    pub is_holding_knife_or_grenade: bool,
    pub held_grenade_color: Option<String>,
    pub aim_line_length: f64,
    pub has_bomb: bool,
    pub show_name: bool,
    pub flash_arc_end_angle: Option<f64>,
    pub defuse_arc_end_angle: Option<f64>,
    pub hostage_pickup_arc_end_angle: Option<f64>,
    pub plant_arc_end_angle: Option<f64>,
}

#[allow(clippy::too_many_arguments)]
pub fn build_player_draw_commands(
    current_players_positions: &[PlayerPosition],
    current_tick: i32,
    tickrate: f64,
    focused_player_id: Option<&str>,
    bombs_defuse_start: &[BombDefuseStart],
    bombs_plant_start: &[BombPlantStart],
    hostages_pick_up_start: &[HostagePickUpStart],
    hostages_picked_up: &[HostagePickedUp],
    show_player_names: bool,
    canvas: &InteractiveCanvasTransform,
) -> Vec<PlayerDrawCommand> {
    let start_angle = -PI / 2.0;
    let player_radius = canvas.zoomed_size(8.0);

    current_players_positions
        .iter()
        .filter(|pos| pos.is_alive)
        .map(|pos| {
            let x = canvas.zoomed_to_radar_x(pos.x, pos.z);
            let y = canvas.zoomed_to_radar_y(pos.y, pos.z);
            let player_id = build_player_id(&pos.player_steam_id, &pos.player_name);
            let is_focused = focused_player_id == Some(player_id.as_str());
            let health_arc_end_angle = if pos.health < 100 {
                let pct = pos.health as f64 / 100.0;
                Some(start_angle + PI * 2.0 * -pct)
            } else {
                None
            };
            let aim_angle_rad = -degrees_to_radians(pos.yaw);
            let is_holding_knife = pos.active_weapon_name == WEAPON_NAME_KNIFE;
            let held_grenade = GrenadeName::from_weapon_name(&pos.active_weapon_name);
            let aim_line_length = if pos.is_scoping {
                canvas.zoomed_size(14.0)
            } else {
                canvas.zoomed_size(10.0)
            };

            let flash_arc_end_angle = if pos.flash_duration_remaining > 0.0 {
                let pct = pos.flash_duration_remaining / MAX_FLASH_DURATION_SECONDS;
                Some(start_angle + PI * 2.0 * pct)
            } else {
                None
            };

            let defuse_arc_end_angle = if pos.is_defusing {
                bombs_defuse_start
                    .iter()
                    .find(|e| e.tick < current_tick)
                    .map(|event| {
                        let required = if pos.has_defuse_kit {
                            DEFUSE_DURATION_WITH_KIT_SECONDS
                        } else {
                            DEFUSE_DURATION_NO_KIT_SECONDS
                        };
                        let pct = (current_tick - event.tick) as f64 / (required * tickrate);
                        start_angle + PI * 2.0 * pct
                    })
            } else {
                None
            };

            let hostage_pickup_arc_end_angle = if pos.is_grabbing_hostage {
                let mut required = if pos.has_defuse_kit {
                    HOSTAGE_UNTIE_WITH_KIT_SECONDS
                } else {
                    HOSTAGE_UNTIE_NO_KIT_SECONDS
                };
                hostages_pick_up_start
                    .iter()
                    .find(|e| {
                        e.tick < current_tick
                            && (e.tick as f64) > current_tick as f64 - required * tickrate
                    })
                    .map(|event| {
                        if !pos.has_defuse_kit {
                            let already_untied = hostages_picked_up.iter().any(|picked| {
                                picked.tick < current_tick
                                    && picked.hostage_entity_id == event.hostage_entity_id
                            });
                            if already_untied {
                                required = HOSTAGE_UNTIE_WITH_KIT_SECONDS;
                            }
                        }
                        let pct = (current_tick - event.tick) as f64 / (required * tickrate);
                        start_angle + PI * 2.0 * pct
                    })
            } else {
                None
            };

            let plant_arc_end_angle = if pos.is_planting {
                bombs_plant_start
                    .iter()
                    .find(|e| e.tick < current_tick)
                    .map(|event| {
                        let pct = (current_tick - event.tick) as f64
                            / (BOMB_PLANT_DURATION_SECONDS * tickrate);
                        start_angle + PI * 2.0 * pct
                    })
            } else {
                None
            };

            PlayerDrawCommand {
                player_id,
                player_name: pos.player_name.clone(),
                x,
                y,
                radius: player_radius,
                stroke_color: if is_focused { "#ff0000" } else { "#ffffff" }.to_string(),
                fill_color: get_team_color(pos.side).to_string(),
                is_focused,
                health_arc_end_angle,
                aim_angle_rad,
                is_holding_knife_or_grenade: is_holding_knife || held_grenade.is_some(),
                held_grenade_color: held_grenade.map(|g| get_grenade_color(g).to_string()),
                aim_line_length,
                has_bomb: pos.has_bomb,
                show_name: show_player_names,
                flash_arc_end_angle,
                defuse_arc_end_angle,
                hostage_pickup_arc_end_angle,
                plant_arc_end_angle,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// use-draw-shots.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimatedShot {
    pub shot: Shot,
    pub time: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShotLineCommand {
    pub start: Vec2,
    pub end: Vec2,
    pub color: String,
    pub line_width: f64,
}

#[derive(Debug, Clone, Default)]
pub struct ShotsAnimator {
    pending: Vec<AnimatedShot>,
}

impl ShotsAnimator {
    pub fn step(
        &mut self,
        shots: &[Shot],
        current_tick: i32,
        show_shots: bool,
        canvas: &InteractiveCanvasTransform,
    ) -> Vec<ShotLineCommand> {
        if !show_shots {
            self.pending.clear();
            return Vec::new();
        }

        let mut cmds = Vec::with_capacity(self.pending.len());
        let player_radius = canvas.zoomed_size(8.0);
        let line_length = canvas.zoomed_size(80.0);
        let line_width = canvas.zoomed_size(1.0);

        for anim in &mut self.pending {
            let x = canvas.zoomed_to_radar_x(anim.shot.x, anim.shot.z);
            let y = canvas.zoomed_to_radar_y(anim.shot.y, anim.shot.z);
            let angle = -degrees_to_radians(anim.shot.player_yaw);
            let start = Vec2 {
                x: x + player_radius * angle.cos(),
                y: y + player_radius * angle.sin(),
            };
            let end = Vec2 {
                x: start.x + line_length * anim.time * angle.cos(),
                y: start.y + line_length * anim.time * angle.sin(),
            };
            cmds.push(ShotLineCommand {
                start,
                end,
                color: get_team_color(anim.shot.player_side).to_string(),
                line_width,
            });
            anim.time += 0.1;
        }

        for shot in shots.iter().filter(|s| s.tick == current_tick) {
            self.pending.push(AnimatedShot {
                shot: shot.clone(),
                time: 0.1,
            });
        }
        self.pending.retain(|anim| anim.time < 1.0);

        cmds
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }
}

// ---------------------------------------------------------------------------
// use-drawable-canvas.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DrawingTool {
    #[default]
    Pen,
    Eraser,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawingToolState {
    pub tool_type: DrawingTool,
    pub color: String,
    pub size: f64,
}

impl Default for DrawingToolState {
    fn default() -> Self {
        Self {
            tool_type: DrawingTool::Pen,
            color: "#ff0000".to_string(),
            size: 2.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawingStroke {
    pub tool: DrawingTool,
    pub color: String,
    pub size: f64,
    pub points: Vec<Vec2>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrokeRenderCommand {
    pub composite_operation: String,
    pub stroke_style: String,
    pub line_width: f64,
    pub points: Vec<Vec2>,
}

#[derive(Debug, Clone, Default)]
pub struct DrawableCanvasState {
    is_drawing: bool,
    strokes: Vec<DrawingStroke>,
    redo_stack: Vec<DrawingStroke>,
    current_stroke: Option<DrawingStroke>,
}

impl DrawableCanvasState {
    pub fn screen_to_world(
        canvas_left: f64,
        canvas_top: f64,
        client_x: f64,
        client_y: f64,
        canvas: &InteractiveCanvasTransform,
    ) -> Vec2 {
        let canvas_x = client_x - canvas_left;
        let canvas_y = client_y - canvas_top;
        Vec2 {
            x: canvas.pixel_to_world_x(canvas_x),
            y: canvas.pixel_to_world_y(canvas_y),
        }
    }

    pub fn begin_stroke(&mut self, tool: &DrawingToolState, world_point: Vec2) {
        self.is_drawing = true;
        self.current_stroke = Some(DrawingStroke {
            tool: tool.tool_type,
            color: tool.color.clone(),
            size: tool.size,
            points: vec![world_point],
        });
        self.redo_stack.clear();
    }

    pub fn move_stroke(&mut self, world_point: Vec2) {
        if !self.is_drawing {
            return;
        }
        if let Some(stroke) = &mut self.current_stroke {
            stroke.points.push(world_point);
        }
    }

    pub fn end_stroke(&mut self) {
        if !self.is_drawing {
            return;
        }
        self.is_drawing = false;
        if let Some(stroke) = self.current_stroke.take() {
            self.strokes.push(stroke);
        }
    }

    pub fn undo(&mut self) {
        if let Some(last) = self.strokes.pop() {
            self.redo_stack.push(last);
        }
    }

    pub fn redo(&mut self) {
        if let Some(last) = self.redo_stack.pop() {
            self.strokes.push(last);
        }
    }

    pub fn clear(&mut self) {
        self.is_drawing = false;
        self.strokes.clear();
        self.redo_stack.clear();
        self.current_stroke = None;
    }

    pub fn build_render_commands(
        &self,
        canvas: &InteractiveCanvasTransform,
    ) -> Vec<StrokeRenderCommand> {
        let mut cmds = Vec::new();
        let all = self.strokes.iter().chain(self.current_stroke.iter());
        for stroke in all {
            if stroke.points.is_empty() {
                continue;
            }
            let (composite_operation, stroke_style) = match stroke.tool {
                DrawingTool::Pen => ("source-over", stroke.color.clone()),
                DrawingTool::Eraser => ("destination-out", "rgba(0,0,0,1)".to_string()),
            };
            cmds.push(StrokeRenderCommand {
                composite_operation: composite_operation.to_string(),
                stroke_style,
                line_width: canvas.zoomed_size(stroke.size),
                points: stroke
                    .points
                    .iter()
                    .map(|p| Vec2 {
                        x: canvas.zoomed_x(p.x),
                        y: canvas.zoomed_y(p.y),
                    })
                    .collect(),
            });
        }
        cmds
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{BombSiteLetter, MapBombDamageSite, TimelinePosition, WeaponType};

    #[test]
    fn degrees_grenade_colors_and_asset_uris() {
        assert!((degrees_to_radians(180.0) - PI).abs() < 1e-12);
        assert_eq!(get_grenade_color(GrenadeName::He), "#268e6c");
        assert_eq!(get_grenade_color(GrenadeName::Smoke), "#737373");
        assert_eq!(get_grenade_color(GrenadeName::Flashbang), "#f9a43f");
        assert_eq!(get_grenade_color(GrenadeName::Incendiary), "#da7b11");
        assert_eq!(get_grenade_color(GrenadeName::Molotov), "#da7b11");
        assert_eq!(get_grenade_color(GrenadeName::Decoy), "#f76d74");
        assert!(get_bomb_image_src().starts_with("data:image/svg+xml;base64,"));
        assert!(get_bomb_explosion_image_src().starts_with("data:image/svg+xml;base64,"));
        assert!(get_chicken_image_src().starts_with("data:image/svg+xml;base64,"));
    }

    #[test]
    fn bomb_damage_painting_and_shockwave() {
        let grid = MapBombDamageGrid {
            origin_x: 0.0,
            origin_y: 100.0,
            cell_size: 100.0,
            columns: 2,
            rows: 1,
        };
        let layer = DecodedMapBombDamageLayer {
            level: RadarLevel::Upper,
            floor_z: vec![0, 0],
            distances: vec![vec![500, MAP_BOMB_DAMAGE_NO_FLOOR]],
        };
        let sphere = compute_sphere_distances(&grid, &layer, Vec3 { x: 50.0, y: 50.0, z: 0.0 });
        assert_eq!(sphere[0], 0.0);
        assert!((sphere[1] - 100.0).abs() < 1e-4);

        let mut pixels = vec![0_u8; 8];
        paint_bomb_damage_layer(&mut pixels, &layer, 0, 1000.0, &sphere, f64::INFINITY);
        assert_eq!(&pixels[0..3], &[255, 64, 160]);
        assert_eq!(pixels[3], (0.62 * 255.0_f64).round() as u8);
        assert_eq!(pixels[7], 0);

        let mut front_pixels = vec![0_u8; 8];
        paint_bomb_damage_layer(&mut front_pixels, &layer, 0, 1000.0, &sphere, 50.0);
        assert_eq!(&front_pixels[0..3], &[255, 255, 255]);

        let decoded = DecodedMapBombDamage {
            grid,
            sites: vec![MapBombDamageSite {
                letter: BombSiteLetter::A,
                min: Vec3::default(),
                max: Vec3 {
                    x: 100.0,
                    y: 100.0,
                    z: 10.0,
                },
                lethal_reach: 1000.0,
            }],
            layers: vec![layer],
        };
        let map = MapInfo {
            name: "de_mirage".to_string(),
            threshold_z: -100.0,
            radar_size: 1024.0,
            radar_file_path: Some("upper.png".to_string()),
            lower_radar_file_path: None,
        };
        let planted = BombPlanted {
            id: 1,
            tick: 100,
            site: "A".to_string(),
            planter_name: "p".to_string(),
            x: 50.0,
            y: 50.0,
            z: 0.0,
        };
        let plan = build_bomb_damage_draw_plan(
            &map,
            true,
            0.8,
            150,
            64.0,
            Some(&planted),
            None,
            None,
            Some(&decoded),
            &InteractiveCanvasTransform::default(),
        );
        assert!(matches!(plan, BombDamageDrawPlan::Baked { alpha, .. } if (alpha - 0.4).abs() < 1e-9));

        let legacy_plan = build_bomb_damage_draw_plan(
            &map,
            true,
            0.8,
            150,
            64.0,
            Some(&planted),
            None,
            None,
            None,
            &InteractiveCanvasTransform::default(),
        );
        assert!(matches!(legacy_plan, BombDamageDrawPlan::Legacy { .. }));
    }

    #[test]
    fn drawable_canvas_undo_redo_clear_and_shots_animator() {
        let canvas = InteractiveCanvasTransform::default();
        let mut draw = DrawableCanvasState::default();
        let pen = DrawingToolState::default();
        let p0 = DrawableCanvasState::screen_to_world(0.0, 0.0, 10.0, 20.0, &canvas);
        draw.begin_stroke(&pen, p0);
        draw.move_stroke(Vec2 { x: 30.0, y: 40.0 });
        draw.end_stroke();
        assert_eq!(draw.build_render_commands(&canvas).len(), 1);
        assert_eq!(draw.build_render_commands(&canvas)[0].composite_operation, "source-over");

        draw.undo();
        assert!(draw.build_render_commands(&canvas).is_empty());
        draw.redo();
        assert_eq!(draw.build_render_commands(&canvas).len(), 1);
        draw.clear();
        assert!(draw.build_render_commands(&canvas).is_empty());

        let mut shots_anim = ShotsAnimator::default();
        let shot = Shot {
            tick: 10,
            round_number: 1,
            player_steam_id: "1".to_string(),
            player_team_name: "A".to_string(),
            player_side: TeamNumber::CT,
            player_yaw: 0.0,
            weapon_name: "M4A4".to_string(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        assert!(shots_anim.step(&[shot.clone()], 10, true, &canvas).is_empty());
        assert_eq!(shots_anim.pending_len(), 1);
        assert_eq!(shots_anim.step(&[], 11, true, &canvas).len(), 1);
        assert!(shots_anim.step(&[], 12, false, &canvas).is_empty());
        assert_eq!(shots_anim.pending_len(), 0);

        let radar = build_map_radar_draw_commands(true, true, 10.0, -5.0, 0.7, &canvas);
        assert_eq!(radar.len(), 2);
        assert_eq!(radar[0].level, RadarLevel::Lower);
        assert_eq!(radar[1].level, RadarLevel::Upper);

        let infernos = build_inferno_draw_commands(
            &[InfernoTimeline {
                z: 0.0,
                convex_hulls: vec![super::super::types::InfernoHull {
                    tick: 10,
                    points: vec![0.0, 0.0, 10.0, 0.0, 10.0, 10.0],
                }],
            }],
            10,
            &canvas,
        );
        assert_eq!(infernos.len(), 1);
        assert_eq!(infernos[0].points.len(), 3);

        let kills = vec![Kill {
            id: 1,
            tick: 5,
            round_number: 1,
            killer_steam_id: "1".to_string(),
            killer_name: "a".to_string(),
            killer_team_name: "A".to_string(),
            killer_side: TeamNumber::CT,
            victim_steam_id: "2".to_string(),
            victim_name: "b".to_string(),
            victim_side: TeamNumber::T,
            victim_x: 10.0,
            victim_y: 20.0,
            victim_z: 0.0,
            weapon_name: "AK-47".to_string(),
            weapon_type: WeaponType::Rifle,
        }];
        assert_eq!(build_death_draw_commands(&kills, 5, true, &canvas).len(), 1);
        assert!(build_death_draw_commands(&kills, 4, true, &canvas).is_empty());

        let chickens = build_chicken_draw_commands(
            &[ChickenTimeline {
                positions: vec![TimelinePosition {
                    tick: 5,
                    x: 1.0,
                    y: 2.0,
                    z: 0.0,
                }],
            }],
            5,
            true,
            &canvas,
        );
        assert_eq!(chickens.len(), 1);
    }
}
