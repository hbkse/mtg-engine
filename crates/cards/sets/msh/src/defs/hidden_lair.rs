use crate::helpers::*;
use crate::ids::HIDDEN_LAIR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Hidden Lair: {T}: Add {C}. {T}: Add {U} or {B}. Activate only if this land entered this turn or if you control a basic land.
pub fn card() -> CardDefinition {
    entered_or_basic_land(HIDDEN_LAIR, "Hidden Lair", [Blue, Black])
}
