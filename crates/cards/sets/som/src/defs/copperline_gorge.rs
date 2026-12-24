use crate::helpers::*;
use crate::ids::COPPERLINE_GORGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Copperline Gorge: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    fastland(COPPERLINE_GORGE, "Copperline Gorge", [Red, Green])
}
