use crate::helpers::*;
use crate::ids::SHIPWRECK_MARSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Shipwreck Marsh: This land enters tapped unless you control two or more other lands. {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    slow_land(SHIPWRECK_MARSH, "Shipwreck Marsh", [Blue, Black])
}
