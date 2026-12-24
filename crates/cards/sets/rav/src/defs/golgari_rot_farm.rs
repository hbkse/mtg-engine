use crate::helpers::*;
use crate::ids::GOLGARI_ROT_FARM;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Golgari Rot Farm: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add the two colors.
pub fn card() -> CardDefinition {
    karoo(
        GOLGARI_ROT_FARM,
        "Golgari Rot Farm",
        [ManaType::Black, ManaType::Green],
    )
}
