// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/analyze-sprays.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/analyze-sprays.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/average-sprays.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/average-sprays.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/spray-weapons.ts

pub mod analyze_sprays;
pub mod average_sprays;
pub mod recoil_model;
pub mod spray_weapons;

pub use analyze_sprays::{
    Spray, SprayAnalysisKill, SprayAnalysisMatch, SprayAnalysisShot, SprayBullet, SprayPoint,
    SpraysSummary, analyze_sprays, summarize_sprays,
};
pub use average_sprays::{WeaponAverageSpray, average_sprays};
pub use recoil_model::{
    FireMode, RecoilModel, RecoilPoint, RecoilTracker, TrackerShot, WeaponInfo,
    create_recoil_tracker, get_spray_pattern, get_weapons,
};
pub use spray_weapons::{
    SprayWeapon, create_spray_recoil_tracker, get_spray_weapon, get_spray_weapon_names,
};
