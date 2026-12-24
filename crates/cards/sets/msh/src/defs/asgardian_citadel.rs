use crate::helpers::*;
use crate::ids::ASGARDIAN_CITADEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Asgardian Citadel: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    gain_land(ASGARDIAN_CITADEL, "Asgardian Citadel", [Red, White])
}
