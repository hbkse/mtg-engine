use crate::helpers::*;
use crate::ids::XANDERS_LOUNGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Xander's Lounge: ({T}: Add {U}, {B}, or {R}.)
// This land enters tapped.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    tri_land(
        XANDERS_LOUNGE,
        "Xander's Lounge",
        ["Island", "Swamp", "Mountain"],
        [Blue, Black, Red],
    )
}
