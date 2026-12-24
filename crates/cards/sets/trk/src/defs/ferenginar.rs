use crate::helpers::*;
use crate::ids::FERENGINAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Green};

// Ferenginar: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    trk_planet(FERENGINAR, "Ferenginar", [Black, Green])
}
