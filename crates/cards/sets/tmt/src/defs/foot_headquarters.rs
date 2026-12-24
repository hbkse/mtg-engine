use crate::helpers::*;
use crate::ids::FOOT_HEADQUARTERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Foot Headquarters: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    gain_land(FOOT_HEADQUARTERS, "Foot Headquarters", [White, Black])
}
