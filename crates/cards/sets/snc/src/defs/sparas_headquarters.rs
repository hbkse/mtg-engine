use crate::helpers::*;
use crate::ids::SPARAS_HEADQUARTERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Spara's Headquarters: ({T}: Add {G}, {W}, or {U}.)
// This land enters tapped.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    tri_land(
        SPARAS_HEADQUARTERS,
        "Spara's Headquarters",
        ["Forest", "Plains", "Island"],
        [Green, White, Blue],
    )
}
