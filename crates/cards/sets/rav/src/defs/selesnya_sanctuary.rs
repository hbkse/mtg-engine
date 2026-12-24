use crate::helpers::*;
use crate::ids::SELESNYA_SANCTUARY;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Selesnya Sanctuary: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add the two colors.
pub fn card() -> CardDefinition {
    karoo(
        SELESNYA_SANCTUARY,
        "Selesnya Sanctuary",
        [ManaType::Green, ManaType::White],
    )
}
