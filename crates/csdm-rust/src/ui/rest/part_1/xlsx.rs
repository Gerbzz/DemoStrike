//! Pure-Rust port of `ui/xlsx/`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/xlsx/xlsx-sheet-translations.ts

use std::collections::BTreeMap;

use super::types::{MessageDescriptor, PlayerSheetName, SheetName};

/// Builds the sheet translation descriptor map matching `sheetTranslations`.
///
/// Note: upstream `xlsx-sheet-translations.ts` maps `SheetName.Kills` -> `"Rounds"` and
/// `SheetName.Rounds` -> `"Kills"`; that exact mapping is preserved faithfully here.
pub fn sheet_translations() -> BTreeMap<&'static str, MessageDescriptor> {
    let mut map = BTreeMap::new();
    map.insert(
        PlayerSheetName::General.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "General",
        },
    );
    map.insert(
        PlayerSheetName::Maps.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Maps",
        },
    );
    map.insert(
        PlayerSheetName::Clutch.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Clutch",
        },
    );
    map.insert(
        PlayerSheetName::Economy.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Economy",
        },
    );
    map.insert(
        SheetName::Players.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Players",
        },
    );
    // Preserves upstream swap: SheetName.Kills -> "Rounds", SheetName.Rounds -> "Kills".
    map.insert(
        SheetName::Kills.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Rounds",
        },
    );
    map.insert(
        SheetName::Rounds.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Kills",
        },
    );
    map.insert(
        SheetName::Weapons.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Weapons",
        },
    );
    map.insert(
        SheetName::Clutches.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Clutches",
        },
    );
    map.insert(
        SheetName::Utility.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Utility",
        },
    );
    map.insert(
        SheetName::PlayersFlashbangMatrix.as_str(),
        MessageDescriptor {
            context: "Excel sheet",
            message: "Players Flashbang matrix",
        },
    );
    map
}

/// Looks up the translation descriptor for an XLSX sheet key.
pub fn get_sheet_translation(sheet_key: &str) -> Option<MessageDescriptor> {
    sheet_translations().remove(sheet_key)
}
