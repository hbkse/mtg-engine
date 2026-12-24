use crate::helpers::*;
use crate::ids::JUNGLE_BASIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Jungle Basin: This land enters tapped.
// When this land enters, sacrifice it unless you return an untapped Forest you control to its owner's hand.
// {T}: Add {C}{G}.
pub fn card() -> CardDefinition {
    return_basic_land(JUNGLE_BASIN, "Jungle Basin", "Forest", ManaType::Green)
}
