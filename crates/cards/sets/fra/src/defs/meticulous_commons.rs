use crate::helpers::*;
use crate::ids::METICULOUS_COMMONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Meticulous Commons: This land enters tapped unless you control a planeswalker. {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    planeswalker_land(METICULOUS_COMMONS, "Meticulous Commons", [White, Black])
}
