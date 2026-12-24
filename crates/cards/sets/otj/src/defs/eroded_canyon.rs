use crate::helpers::*;
use crate::ids::ERODED_CANYON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Eroded Canyon: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    desert_tapland(ERODED_CANYON, "Eroded Canyon", [Blue, Red])
}
