use crate::helpers::*;
use crate::ids::DARK_FORTRESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Dark Fortress: {T}: Add {C}. {T}: Add {B} or {R}. Activate only if this land entered this turn or if you control a basic land.
pub fn card() -> CardDefinition {
    entered_or_basic_land(DARK_FORTRESS, "Dark Fortress", [Black, Red])
}
