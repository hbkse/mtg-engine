use crate::helpers::*;
use crate::ids::FESTERING_GULCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Festering Gulch: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    desert_tapland(FESTERING_GULCH, "Festering Gulch", [Black, Green])
}
