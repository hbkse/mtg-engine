use crate::helpers::*;
use crate::ids::AZORIUS_CHANCERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Azorius Chancery: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add {W}{U}.
pub fn card() -> CardDefinition {
    karoo(AZORIUS_CHANCERY, "Azorius Chancery", [White, Blue])
}
