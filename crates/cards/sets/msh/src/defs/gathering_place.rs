use crate::helpers::*;
use crate::ids::GATHERING_PLACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Gathering Place: {T}: Add {C}. {T}: Add {G} or {W}. Activate only if this land entered this turn or if you control a basic land.
pub fn card() -> CardDefinition {
    entered_or_basic_land(GATHERING_PLACE, "Gathering Place", [Green, White])
}
