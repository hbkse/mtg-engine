use crate::helpers::*;
use crate::ids::FORMIDABLE_COMMONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Formidable Commons: This land enters tapped unless you control a planeswalker. {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    planeswalker_land(FORMIDABLE_COMMONS, "Formidable Commons", [Black, Green])
}
