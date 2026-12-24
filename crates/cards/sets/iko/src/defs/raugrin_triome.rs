use crate::helpers::*;
use crate::ids::RAUGRIN_TRIOME;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Raugrin Triome: ({T}: Add {U}, {R}, or {W}.)
// This land enters tapped.
// Cycling {3}
pub fn card() -> CardDefinition {
    tri_land(
        RAUGRIN_TRIOME,
        "Raugrin Triome",
        ["Island", "Mountain", "Plains"],
        [ManaType::Blue, ManaType::Red, ManaType::White],
    )
}
