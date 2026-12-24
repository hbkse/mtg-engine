use crate::helpers::*;
use crate::ids::EVERGLADES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Everglades: This land enters tapped.
// When this land enters, sacrifice it unless you return an untapped Swamp you control to its owner's hand.
// {T}: Add {C}{B}.
pub fn card() -> CardDefinition {
    return_basic_land(EVERGLADES, "Everglades", "Swamp", ManaType::Black)
}
