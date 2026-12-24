use crate::helpers::*;
use crate::ids::GRUUL_TURF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Gruul Turf: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add {R}{G}.
pub fn card() -> CardDefinition {
    karoo(GRUUL_TURF, "Gruul Turf", [Red, Green])
}
