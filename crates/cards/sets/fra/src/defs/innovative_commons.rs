use crate::helpers::*;
use crate::ids::INNOVATIVE_COMMONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Innovative Commons: This land enters tapped unless you control a planeswalker. {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    planeswalker_land(INNOVATIVE_COMMONS, "Innovative Commons", [Blue, Red])
}
