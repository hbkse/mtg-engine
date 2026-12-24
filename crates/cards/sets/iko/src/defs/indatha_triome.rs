use crate::helpers::*;
use crate::ids::INDATHA_TRIOME;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Indatha Triome: ({T}: Add {W}, {B}, or {G}.)
// This land enters tapped.
// Cycling {3}
pub fn card() -> CardDefinition {
    tri_land(
        INDATHA_TRIOME,
        "Indatha Triome",
        ["Plains", "Swamp", "Forest"],
        [ManaType::White, ManaType::Black, ManaType::Green],
    )
}
