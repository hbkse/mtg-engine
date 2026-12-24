use crate::helpers::*;
use crate::ids::KAROO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Karoo: This land enters tapped.
// When this land enters, sacrifice it unless you return an untapped Plains you control to its owner's hand.
// {T}: Add {C}{W}.
pub fn card() -> CardDefinition {
    return_basic_land(KAROO, "Karoo", "Plains", ManaType::White)
}
