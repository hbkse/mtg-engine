use crate::helpers::*;
use crate::ids::CORAL_ATOLL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Coral Atoll: This land enters tapped.
// When this land enters, sacrifice it unless you return an untapped Island you control to its owner's hand.
// {T}: Add {C}{U}.
pub fn card() -> CardDefinition {
    return_basic_land(CORAL_ATOLL, "Coral Atoll", "Island", ManaType::Blue)
}
