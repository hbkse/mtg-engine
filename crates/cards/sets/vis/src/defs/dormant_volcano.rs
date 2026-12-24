use crate::helpers::*;
use crate::ids::DORMANT_VOLCANO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Dormant Volcano: This land enters tapped.
// When this land enters, sacrifice it unless you return an untapped Mountain you control to its owner's hand.
// {T}: Add {C}{R}.
pub fn card() -> CardDefinition {
    return_basic_land(
        DORMANT_VOLCANO,
        "Dormant Volcano",
        "Mountain",
        ManaType::Red,
    )
}
