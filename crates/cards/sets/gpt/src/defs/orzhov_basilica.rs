use crate::helpers::*;
use crate::ids::ORZHOV_BASILICA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Orzhov Basilica: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add {W}{B}.
pub fn card() -> CardDefinition {
    karoo(ORZHOV_BASILICA, "Orzhov Basilica", [White, Black])
}
