use crate::helpers::*;
use crate::ids::SIMIC_GROWTH_CHAMBER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Simic Growth Chamber: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add {G}{U}.
pub fn card() -> CardDefinition {
    karoo(SIMIC_GROWTH_CHAMBER, "Simic Growth Chamber", [Green, Blue])
}
