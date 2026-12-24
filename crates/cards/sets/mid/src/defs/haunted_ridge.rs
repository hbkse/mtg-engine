use crate::helpers::*;
use crate::ids::HAUNTED_RIDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Haunted Ridge: This land enters tapped unless you control two or more other lands. {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    slow_land(HAUNTED_RIDGE, "Haunted Ridge", [Black, Red])
}
