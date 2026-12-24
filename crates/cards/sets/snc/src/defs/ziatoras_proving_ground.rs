use crate::helpers::*;
use crate::ids::ZIATORAS_PROVING_GROUND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Ziatora's Proving Ground: ({T}: Add {B}, {R}, or {G}.)
// This land enters tapped.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    tri_land(
        ZIATORAS_PROVING_GROUND,
        "Ziatora's Proving Ground",
        ["Swamp", "Mountain", "Forest"],
        [Black, Red, Green],
    )
}
