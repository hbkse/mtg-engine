use crate::helpers::*;
use crate::ids::GLEAMING_BASTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Gleaming Bastion: {T}: Add {C}. {T}: Add {W} or {U}. Activate only if this land entered this turn or if you control a basic land.
pub fn card() -> CardDefinition {
    entered_or_basic_land(GLEAMING_BASTION, "Gleaming Bastion", [White, Blue])
}
