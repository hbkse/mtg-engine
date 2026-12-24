use crate::helpers::*;
use crate::ids::ZAGOTH_TRIOME;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Zagoth Triome: ({T}: Add {B}, {G}, or {U}.)
// This land enters tapped.
// Cycling {3}
pub fn card() -> CardDefinition {
    tri_land(
        ZAGOTH_TRIOME,
        "Zagoth Triome",
        ["Swamp", "Forest", "Island"],
        [ManaType::Black, ManaType::Green, ManaType::Blue],
    )
}
