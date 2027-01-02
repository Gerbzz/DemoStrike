// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/counter-strike/is-defuse-map-from-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/counter-strike/supported-demo-sources.ts

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// Counter-Strike game identifier matching `@akiver/cs-demo-analyzer` `Game`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    CSGO,
    #[serde(rename = "CS2")]
    CS2,
    #[serde(rename = "CS2 LT")]
    CS2LT,
}

impl Game {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CSGO => "CSGO",
            Self::CS2 => "CS2",
            Self::CS2LT => "CS2 LT",
        }
    }
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Counter-Strike demo source matching `@akiver/cs-demo-analyzer` `DemoSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoSource {
    #[serde(rename = "cevo")]
    Cevo,
    #[serde(rename = "challengermode")]
    Challengermode,
    #[serde(rename = "ebot")]
    Ebot,
    #[serde(rename = "esea")]
    Esea,
    #[serde(rename = "esl")]
    Esl,
    #[serde(rename = "esplay")]
    Esplay,
    #[serde(rename = "esportal")]
    Esportal,
    #[serde(rename = "esportligaen")]
    Esportligaen,
    #[serde(rename = "faceit")]
    FaceIt,
    #[serde(rename = "fastcup")]
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "gamersclub")]
    Gamersclub,
    #[serde(rename = "matchzy")]
    MatchZy,
    #[serde(rename = "perfectworld")]
    PerfectWorld,
    #[serde(rename = "popflash")]
    Popflash,
    #[serde(rename = "pracc")]
    Pracc,
    #[serde(rename = "renown")]
    Renown,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "xplay")]
    Xplay,
}

/// Team number matching `@akiver/cs-demo-analyzer` `TeamNumber`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TeamNumber {
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    CT = 3,
}

impl TeamNumber {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Unassigned),
            1 => Some(Self::Spectator),
            2 => Some(Self::T),
            3 => Some(Self::CT),
            _ => None,
        }
    }
}

impl Serialize for TeamNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.as_u8())
    }
}

impl<'de> Deserialize<'de> for TeamNumber {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let v = u8::deserialize(deserializer)?;
        Self::from_u8(v).ok_or_else(|| serde::de::Error::custom(format!("unknown TeamNumber: {v}")))
    }
}

/// Weapon name matching `@akiver/cs-demo-analyzer` `WeaponName`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponName {
    #[serde(rename = "AK-47")]
    AK47,
    #[serde(rename = "AUG")]
    AUG,
    #[serde(rename = "AWP")]
    AWP,
    #[serde(rename = "C4")]
    Bomb,
    #[serde(rename = "CZ75 Auto")]
    CZ75,
    #[serde(rename = "Decoy Grenade")]
    Decoy,
    #[serde(rename = "Desert Eagle")]
    Deagle,
    #[serde(rename = "Defuse Kit")]
    DefuseKit,
    #[serde(rename = "Dual Berettas")]
    DualBerettas,
    #[serde(rename = "FAMAS")]
    Famas,
    #[serde(rename = "Five-SeveN")]
    FiveSeven,
    #[serde(rename = "Flashbang")]
    Flashbang,
    #[serde(rename = "G3SG1")]
    G3SG1,
    #[serde(rename = "Galil AR")]
    GalilAR,
    #[serde(rename = "Glock-18")]
    Glock,
    #[serde(rename = "HE Grenade")]
    HEGrenade,
    #[serde(rename = "Kevlar + Helmet")]
    Helmet,
    #[serde(rename = "Kevlar Vest")]
    Kevlar,
    #[serde(rename = "Incendiary Grenade")]
    Incendiary,
    #[serde(rename = "Knife")]
    Knife,
    #[serde(rename = "M249")]
    M249,
    #[serde(rename = "M4A1")]
    M4A1,
    #[serde(rename = "M4A4")]
    M4A4,
    #[serde(rename = "MAC-10")]
    Mac10,
    #[serde(rename = "MAG-7")]
    MAG7,
    #[serde(rename = "Molotov")]
    Molotov,
    #[serde(rename = "MP5-SD")]
    MP5,
    #[serde(rename = "MP7")]
    MP7,
    #[serde(rename = "MP9")]
    MP9,
    #[serde(rename = "Negev")]
    Negev,
    #[serde(rename = "Nova")]
    Nova,
    #[serde(rename = "P2000")]
    P2000,
    #[serde(rename = "P250")]
    P250,
    #[serde(rename = "P90")]
    P90,
    #[serde(rename = "PP-Bizon")]
    PPBizon,
    #[serde(rename = "R8 Revolver")]
    Revolver,
    #[serde(rename = "Sawed-Off")]
    SawedOff,
    #[serde(rename = "SCAR-20")]
    Scar20,
    #[serde(rename = "SSG 08")]
    Scout,
    #[serde(rename = "SG 553")]
    SG553,
    #[serde(rename = "Smoke Grenade")]
    Smoke,
    #[serde(rename = "Tec-9")]
    Tec9,
    #[serde(rename = "UMP-45")]
    UMP45,
    #[serde(rename = "Unknown")]
    Unknown,
    #[serde(rename = "USP-S")]
    USP,
    #[serde(rename = "World")]
    World,
    #[serde(rename = "XM1014")]
    XM1014,
    #[serde(rename = "Zeus x27")]
    Zeus,
}

impl WeaponName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AK47 => "AK-47",
            Self::AUG => "AUG",
            Self::AWP => "AWP",
            Self::Bomb => "C4",
            Self::CZ75 => "CZ75 Auto",
            Self::Decoy => "Decoy Grenade",
            Self::Deagle => "Desert Eagle",
            Self::DefuseKit => "Defuse Kit",
            Self::DualBerettas => "Dual Berettas",
            Self::Famas => "FAMAS",
            Self::FiveSeven => "Five-SeveN",
            Self::Flashbang => "Flashbang",
            Self::G3SG1 => "G3SG1",
            Self::GalilAR => "Galil AR",
            Self::Glock => "Glock-18",
            Self::HEGrenade => "HE Grenade",
            Self::Helmet => "Kevlar + Helmet",
            Self::Kevlar => "Kevlar Vest",
            Self::Incendiary => "Incendiary Grenade",
            Self::Knife => "Knife",
            Self::M249 => "M249",
            Self::M4A1 => "M4A1",
            Self::M4A4 => "M4A4",
            Self::Mac10 => "MAC-10",
            Self::MAG7 => "MAG-7",
            Self::Molotov => "Molotov",
            Self::MP5 => "MP5-SD",
            Self::MP7 => "MP7",
            Self::MP9 => "MP9",
            Self::Negev => "Negev",
            Self::Nova => "Nova",
            Self::P2000 => "P2000",
            Self::P250 => "P250",
            Self::P90 => "P90",
            Self::PPBizon => "PP-Bizon",
            Self::Revolver => "R8 Revolver",
            Self::SawedOff => "Sawed-Off",
            Self::Scar20 => "SCAR-20",
            Self::Scout => "SSG 08",
            Self::SG553 => "SG 553",
            Self::Smoke => "Smoke Grenade",
            Self::Tec9 => "Tec-9",
            Self::UMP45 => "UMP-45",
            Self::Unknown => "Unknown",
            Self::USP => "USP-S",
            Self::World => "World",
            Self::XM1014 => "XM1014",
            Self::Zeus => "Zeus x27",
        }
    }
}

impl fmt::Display for WeaponName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/counter-strike/is-defuse-map-from-name.ts
pub fn is_defuse_map_from_name(map_name: &str) -> bool {
    map_name.starts_with("de_")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/counter-strike/supported-demo-sources.ts
pub const SUPPORTED_DEMO_SOURCES_CSGO: &[DemoSource] = &[
    DemoSource::Challengermode,
    DemoSource::Ebot,
    DemoSource::Esea,
    DemoSource::Esl,
    DemoSource::Esportal,
    DemoSource::FaceIt,
    DemoSource::Fastcup,
    DemoSource::FiveEPlay,
    DemoSource::PerfectWorld,
    DemoSource::Popflash,
    DemoSource::Valve,
];

pub const SUPPORTED_DEMO_SOURCES_CS2: &[DemoSource] = &[
    DemoSource::Challengermode,
    DemoSource::Ebot,
    DemoSource::Esl,
    DemoSource::Esplay,
    DemoSource::Esportal,
    DemoSource::Esportligaen,
    DemoSource::FaceIt,
    DemoSource::Fastcup,
    DemoSource::FiveEPlay,
    DemoSource::MatchZy,
    DemoSource::PerfectWorld,
    DemoSource::Pracc,
    DemoSource::Renown,
    DemoSource::Valve,
    DemoSource::Xplay,
];

pub const SUPPORTED_DEMO_SOURCES_CS2LT: &[DemoSource] = &[
    DemoSource::Challengermode,
    DemoSource::FaceIt,
    DemoSource::Valve,
];

pub const fn supported_demo_sources_per_game(game: Game) -> &'static [DemoSource] {
    match game {
        Game::CSGO => SUPPORTED_DEMO_SOURCES_CSGO,
        Game::CS2 => SUPPORTED_DEMO_SOURCES_CS2,
        Game::CS2LT => SUPPORTED_DEMO_SOURCES_CS2LT,
    }
}

pub fn is_demo_source_supported(game: Game, source: DemoSource) -> bool {
    supported_demo_sources_per_game(game).contains(&source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defuse_map_detection() {
        assert!(is_defuse_map_from_name("de_mirage"));
        assert!(is_defuse_map_from_name("de_dust2"));
        assert!(!is_defuse_map_from_name("cs_office"));
        assert!(!is_defuse_map_from_name("ar_shoots"));
        assert!(!is_defuse_map_from_name("DE_MIRAGE"));
    }

    #[test]
    fn supported_demo_sources_match_game_matrix() {
        assert_eq!(supported_demo_sources_per_game(Game::CSGO).len(), 11);
        assert_eq!(supported_demo_sources_per_game(Game::CS2).len(), 15);
        assert_eq!(supported_demo_sources_per_game(Game::CS2LT).len(), 3);

        assert!(is_demo_source_supported(Game::CSGO, DemoSource::Esea));
        assert!(!is_demo_source_supported(Game::CS2, DemoSource::Esea));
        assert!(is_demo_source_supported(Game::CS2, DemoSource::MatchZy));
        assert!(is_demo_source_supported(Game::CS2, DemoSource::Renown));
        assert!(!is_demo_source_supported(Game::CSGO, DemoSource::Renown));
        assert!(is_demo_source_supported(Game::CS2LT, DemoSource::Valve));
        assert!(!is_demo_source_supported(Game::CS2LT, DemoSource::Ebot));
    }
}
