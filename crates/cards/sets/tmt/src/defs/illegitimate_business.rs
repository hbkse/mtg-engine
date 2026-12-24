use crate::helpers::*;
use crate::ids::ILLEGITIMATE_BUSINESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Illegitimate Business: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    gain_land(
        ILLEGITIMATE_BUSINESS,
        "Illegitimate Business",
        [Black, Green],
    )
}
