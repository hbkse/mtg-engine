use crate::helpers::*;
use crate::ids::KETRIA_TRIOME;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Ketria Triome: ({T}: Add {G}, {U}, or {R}.)
// This land enters tapped.
// Cycling {3}
pub fn card() -> CardDefinition {
    tri_land(
        KETRIA_TRIOME,
        "Ketria Triome",
        ["Forest", "Island", "Mountain"],
        [ManaType::Green, ManaType::Blue, ManaType::Red],
    )
}
