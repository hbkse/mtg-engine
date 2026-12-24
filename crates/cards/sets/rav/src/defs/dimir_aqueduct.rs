use crate::helpers::*;
use crate::ids::DIMIR_AQUEDUCT;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Dimir Aqueduct: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add the two colors.
pub fn card() -> CardDefinition {
    karoo(
        DIMIR_AQUEDUCT,
        "Dimir Aqueduct",
        [ManaType::Blue, ManaType::Black],
    )
}
