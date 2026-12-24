use crate::helpers::*;
use crate::ids::SOURED_SPRINGS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Soured Springs: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    desert_tapland(SOURED_SPRINGS, "Soured Springs", [Blue, Black])
}
