use crate::helpers::*;
use crate::ids::STARK_INDUSTRIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Stark Industries: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    gain_land(STARK_INDUSTRIES, "Stark Industries", [Blue, Red])
}
