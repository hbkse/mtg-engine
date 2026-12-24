use crate::helpers::*;
use crate::ids::ORION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, Red};

// Orion: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    trk_planet(ORION, "Orion", [Red, Green])
}
