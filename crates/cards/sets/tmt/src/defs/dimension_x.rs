use crate::helpers::*;
use crate::ids::DIMENSION_X;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Dimension X: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    gain_land(DIMENSION_X, "Dimension X", [Red, White])
}
