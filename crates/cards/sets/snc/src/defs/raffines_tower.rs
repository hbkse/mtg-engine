use crate::helpers::*;
use crate::ids::RAFFINES_TOWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Raffine's Tower: ({T}: Add {W}, {U}, or {B}.)
// This land enters tapped.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    tri_land(
        RAFFINES_TOWER,
        "Raffine's Tower",
        ["Plains", "Island", "Swamp"],
        [White, Blue, Black],
    )
}
