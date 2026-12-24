use crate::helpers::*;
use crate::ids::RAKDOS_CARNARIUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Rakdos Carnarium: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add {B}{R}.
pub fn card() -> CardDefinition {
    karoo(RAKDOS_CARNARIUM, "Rakdos Carnarium", [Black, Red])
}
