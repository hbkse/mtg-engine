use crate::helpers::*;
use crate::ids::TCRI_BUILDING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// TCRI Building: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    gain_land(TCRI_BUILDING, "TCRI Building", [Blue, Red])
}
