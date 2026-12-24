use crate::helpers::*;
use crate::ids::LUSH_OASIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Lush Oasis: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    desert_tapland(LUSH_OASIS, "Lush Oasis", [Green, Blue])
}
