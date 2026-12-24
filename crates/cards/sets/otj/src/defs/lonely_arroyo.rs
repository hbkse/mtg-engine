use crate::helpers::*;
use crate::ids::LONELY_ARROYO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Lonely Arroyo: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    desert_tapland(LONELY_ARROYO, "Lonely Arroyo", [White, Blue])
}
