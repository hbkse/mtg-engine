use crate::helpers::*;
use crate::ids::IZZET_BOILERWORKS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Izzet Boilerworks: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add {U}{R}.
pub fn card() -> CardDefinition {
    karoo(IZZET_BOILERWORKS, "Izzet Boilerworks", [Blue, Red])
}
