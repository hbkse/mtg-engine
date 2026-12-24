use crate::helpers::*;
use crate::ids::RISA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, White};

// Risa: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    trk_planet(RISA, "Risa", [Green, White])
}
