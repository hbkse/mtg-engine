use crate::helpers::*;
use crate::ids::SAVAI_TRIOME;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Savai Triome: ({T}: Add {R}, {W}, or {B}.)
// This land enters tapped.
// Cycling {3}
pub fn card() -> CardDefinition {
    tri_land(
        SAVAI_TRIOME,
        "Savai Triome",
        ["Mountain", "Plains", "Swamp"],
        [ManaType::Red, ManaType::White, ManaType::Black],
    )
}
