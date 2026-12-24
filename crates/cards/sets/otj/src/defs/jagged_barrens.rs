use crate::helpers::*;
use crate::ids::JAGGED_BARRENS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Jagged Barrens: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    desert_tapland(JAGGED_BARRENS, "Jagged Barrens", [Black, Red])
}
