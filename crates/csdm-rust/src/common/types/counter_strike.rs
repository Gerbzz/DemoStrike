// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/counter-strike.ts
//! Counter-Strike domain enums, constants, and rank types originally re-exported
//! from `@akiver/cs-demo-analyzer`.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error returned when converting an integer into a typed Counter-Strike enum fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("invalid {enum_name} value: {value}")]
pub struct InvalidIntEnumError {
    pub enum_name: &'static str,
    pub value: i32,
}

/// Defines a `#[repr(i32)]` enum that serializes and deserializes as its exact integer value
/// in JSON (matching TypeScript numeric const enums).
macro_rules! int_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$vmeta:meta])*
                $variant:ident = $val:expr
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(i32)]
        $vis enum $name {
            $(
                $(#[$vmeta])*
                $variant = $val,
            )+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[
                $(Self::$variant,)+
            ];

            pub const fn as_i32(self) -> i32 {
                self as i32
            }

            pub const fn from_i32(value: i32) -> Option<Self> {
                match value {
                    $($val => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }

        impl From<$name> for i32 {
            fn from(value: $name) -> Self {
                value.as_i32()
            }
        }

        impl TryFrom<i32> for $name {
            type Error = super::counter_strike::InvalidIntEnumError;

            fn try_from(value: i32) -> Result<Self, Self::Error> {
                Self::from_i32(value).ok_or(super::counter_strike::InvalidIntEnumError {
                    enum_name: stringify!($name),
                    value,
                })
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                serializer.serialize_i32(self.as_i32())
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct IntEnumVisitor;

                impl<'de> serde::de::Visitor<'de> for IntEnumVisitor {
                    type Value = $name;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "a valid integer for {}", stringify!($name))
                    }

                    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
                    where
                        E: serde::de::Error,
                    {
                        let n = i32::try_from(v).map_err(|_| {
                            E::invalid_value(serde::de::Unexpected::Signed(v), &self)
                        })?;
                        $name::from_i32(n)
                            .ok_or_else(|| E::invalid_value(serde::de::Unexpected::Signed(v), &self))
                    }

                    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
                    where
                        E: serde::de::Error,
                    {
                        let n = i32::try_from(v).map_err(|_| {
                            E::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                        })?;
                        $name::from_i32(n)
                            .ok_or_else(|| E::invalid_value(serde::de::Unexpected::Unsigned(v), &self))
                    }
                }

                deserializer.deserialize_any(IntEnumVisitor)
            }
        }
    };
}

pub(super) use int_enum;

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
    pub const ALL: &'static [Self] = &[Self::CSGO, Self::CS2, Self::CS2LT];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CSGO => "CSGO",
            Self::CS2 => "CS2",
            Self::CS2LT => "CS2 LT",
        }
    }

    pub fn from_str_value(value: &str) -> Option<Self> {
        match value {
            "CSGO" => Some(Self::CSGO),
            "CS2" => Some(Self::CS2),
            "CS2 LT" => Some(Self::CS2LT),
            _ => None,
        }
    }
}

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

impl DemoSource {
    pub const ALL: &'static [Self] = &[
        Self::Cevo,
        Self::Challengermode,
        Self::Ebot,
        Self::Esea,
        Self::Esl,
        Self::Esplay,
        Self::Esportal,
        Self::Esportligaen,
        Self::FaceIt,
        Self::Fastcup,
        Self::FiveEPlay,
        Self::Gamersclub,
        Self::MatchZy,
        Self::PerfectWorld,
        Self::Popflash,
        Self::Pracc,
        Self::Renown,
        Self::Unknown,
        Self::Valve,
        Self::Xplay,
    ];
}

pub const SUPPORTED_DEMO_SOURCES: &[DemoSource] = &[
    DemoSource::Challengermode,
    DemoSource::Ebot,
    DemoSource::Esea,
    DemoSource::Esl,
    DemoSource::Esplay,
    DemoSource::Esportal,
    DemoSource::Esportligaen,
    DemoSource::FaceIt,
    DemoSource::FiveEPlay,
    DemoSource::Fastcup,
    DemoSource::Gamersclub,
    DemoSource::MatchZy,
    DemoSource::PerfectWorld,
    DemoSource::Popflash,
    DemoSource::Pracc,
    DemoSource::Renown,
    DemoSource::Valve,
    DemoSource::Xplay,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    POV,
    #[serde(rename = "GOTV")]
    GOTV,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExportFormat {
    #[serde(rename = "csv")]
    CSV,
    #[serde(rename = "json")]
    JSON,
    /// Special CSV export dedicated to the application CS Demo Manager.
    #[serde(rename = "csdm")]
    CSDM,
}

int_enum! {
    pub enum TeamNumber {
        UNASSIGNED = 0,
        SPECTATOR = 1,
        T = 2,
        CT = 3,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TeamLetter {
    #[serde(rename = "A")]
    A,
    #[serde(rename = "B")]
    B,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponType {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "pistol")]
    Pistol,
    #[serde(rename = "smg")]
    SMG,
    #[serde(rename = "shotgun")]
    Shotgun,
    #[serde(rename = "rifle")]
    Rifle,
    #[serde(rename = "sniper")]
    Sniper,
    #[serde(rename = "machine_gun")]
    MachineGun,
    #[serde(rename = "grenade")]
    Grenade,
    #[serde(rename = "equipment")]
    Equipment,
    #[serde(rename = "melee")]
    Melee,
    #[serde(rename = "world")]
    World,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrenadeName {
    #[serde(rename = "Smoke Grenade")]
    Smoke,
    #[serde(rename = "Flashbang")]
    Flashbang,
    #[serde(rename = "HE Grenade")]
    HE,
    #[serde(rename = "Decoy Grenade")]
    Decoy,
    #[serde(rename = "Molotov")]
    Molotov,
    #[serde(rename = "Incendiary Grenade")]
    Incendiary,
}

impl From<GrenadeName> for WeaponName {
    fn from(value: GrenadeName) -> Self {
        match value {
            GrenadeName::Smoke => WeaponName::Smoke,
            GrenadeName::Flashbang => WeaponName::Flashbang,
            GrenadeName::HE => WeaponName::HEGrenade,
            GrenadeName::Decoy => WeaponName::Decoy,
            GrenadeName::Molotov => WeaponName::Molotov,
            GrenadeName::Incendiary => WeaponName::Incendiary,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EconomyType {
    #[serde(rename = "pistol")]
    Pistol,
    #[serde(rename = "eco")]
    Eco,
    #[serde(rename = "semi")]
    Semi,
    #[serde(rename = "force-buy")]
    ForceBuy,
    #[serde(rename = "full")]
    Full,
}

int_enum! {
    /// Values come from https://github.com/alliedmodders/sourcemod/blob/master/plugins/include/cstrike.inc#L53
    pub enum RoundEndReason {
        StillInProgress = 0,
        TargetBombed = 1,
        VipEscaped = 2,
        VipKilled = 3,
        TerroristsEscaped = 4,
        CounterTerroristsStoppedEscape = 5,
        TerroristsStopped = 6,
        BombDefused = 7,
        CtWin = 8,
        TerroristWin = 9,
        Draw = 10,
        HostagesRescued = 11,
        TargetSaved = 12,
        HostagesNotRescued = 13,
        TerroristsNotEscaped = 14,
        VipNotEscaped = 15,
        GameStart = 16,
        TerroristsSurrender = 17,
        CounterTerroristsSurrender = 18,
        TerroristsPlanted = 19,
        CounterTerroristsReachedHostage = 20,
    }
}

int_enum! {
    pub enum PlayerColor {
        Grey = -1,
        Yellow = 0,
        Purple = 1,
        Green = 2,
        Blue = 3,
        Orange = 4,
    }
}

int_enum! {
    pub enum HitGroup {
        Generic = 0,
        Head = 1,
        Chest = 2,
        Stomach = 3,
        LeftArm = 4,
        RightArm = 5,
        LeftLeg = 6,
        RightLeg = 7,
        Neck = 8,
        Gear = 10,
    }
}

int_enum! {
    /// Values come from the file "gamemodes.txt" located inside pak01_dir.vpk of CS2.
    pub enum GameType {
        Classic = 0,
        GunGame = 1,
        Training = 2,
        Custom = 3,
        CoOperative = 4,
        Skirmish = 5,
        FFA = 6,
    }
}

int_enum! {
    pub enum HostageState {
        Idle = 0,
        BeingUntied = 1,
        GettingPickedUp = 2,
        BeingCarried = 3,
        FollowingPlayer = 4,
        GettingDropped = 5,
        Rescued = 6,
        Dead = 7,
    }
}

int_enum! {
    pub enum CsgoRankType {
        Unknown = -1,
        None = 0,
        ClassicCompetitive = 6,
        Wingman2v2 = 7,
        DangerZone = 10,
    }
}

int_enum! {
    pub enum Cs2RankType {
        Unknown = -1,
        None = 0,
        Wingman2v2 = 7,
        PremierMode = 11,
        ClassicCompetitive = 12,
    }
}

int_enum! {
    /// Union of `CsgoRankType` and `Cs2RankType`.
    pub enum RankType {
        Unknown = -1,
        None = 0,
        CsgoClassicCompetitive = 6,
        Wingman2v2 = 7,
        DangerZone = 10,
        PremierMode = 11,
        Cs2ClassicCompetitive = 12,
    }
}

impl From<CsgoRankType> for RankType {
    fn from(value: CsgoRankType) -> Self {
        match value {
            CsgoRankType::Unknown => Self::Unknown,
            CsgoRankType::None => Self::None,
            CsgoRankType::ClassicCompetitive => Self::CsgoClassicCompetitive,
            CsgoRankType::Wingman2v2 => Self::Wingman2v2,
            CsgoRankType::DangerZone => Self::DangerZone,
        }
    }
}

impl From<Cs2RankType> for RankType {
    fn from(value: Cs2RankType) -> Self {
        match value {
            Cs2RankType::Unknown => Self::Unknown,
            Cs2RankType::None => Self::None,
            Cs2RankType::Wingman2v2 => Self::Wingman2v2,
            Cs2RankType::PremierMode => Self::PremierMode,
            Cs2RankType::ClassicCompetitive => Self::Cs2ClassicCompetitive,
        }
    }
}

int_enum! {
    pub enum CompetitiveRank {
        Unknown = 0,
        SilverI = 1,
        SilverII = 2,
        SilverIII = 3,
        SilverIV = 4,
        SilverElite = 5,
        SilverEliteMaster = 6,
        GoldNovaI = 7,
        GoldNovaII = 8,
        GoldNovaIII = 9,
        GoldNovaMaster = 10,
        MasterGuardianI = 11,
        MasterGuardianII = 12,
        MasterGuardianElite = 13,
        DistinguishedMasterGuardian = 14,
        LegendaryEagle = 15,
        LegendaryEagleMaster = 16,
        SupremeMasterFirstClass = 17,
        GlobalElite = 18,
    }
}

/// CS2 Premier rating (integer).
pub type PremierRank = i32;

/// Either a `CompetitiveRank` (`0..=18`) or a `PremierRank` rating integer.
pub type Rank = i32;

/// Game mode as a string reported in `CSVCMsg_ServerInfo` messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameMode {
    #[serde(rename = "casual")]
    Casual,
    #[serde(rename = "premier")]
    Premier,
    #[serde(rename = "competitive")]
    Competitive,
    #[serde(rename = "scrimcomp2v2")]
    Scrimmage2V2,
    #[serde(rename = "scrimcomp5v5")]
    Scrimmage5V5,
    #[serde(rename = "deathmatch")]
    Deathmatch,
    #[serde(rename = "gungameprogressive")]
    GunGameProgressive,
    #[serde(rename = "gungametrbomb")]
    GunGameBomb,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "cooperative")]
    CoOperative,
    #[serde(rename = "coopmission")]
    CoOperativeMission,
    #[serde(rename = "skirmish")]
    Skirmish,
    #[serde(rename = "survival")]
    Survival,
}
