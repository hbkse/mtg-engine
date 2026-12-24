use crate::helpers::*;
use crate::ids::SUBTERRANEAN_CAVERN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Subterranean Cavern: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    gain_land(SUBTERRANEAN_CAVERN, "Subterranean Cavern", [Black, Green])
}
