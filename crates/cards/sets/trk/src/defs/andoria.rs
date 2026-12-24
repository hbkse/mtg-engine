use crate::helpers::*;
use crate::ids::ANDORIA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Red};

// Andoria: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    trk_planet(ANDORIA, "Andoria", [Blue, Red])
}
