use crate::helpers::*;
use crate::ids::BRISTLING_BACKWOODS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Bristling Backwoods: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    desert_tapland(BRISTLING_BACKWOODS, "Bristling Backwoods", [Red, Green])
}
