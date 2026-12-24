use crate::helpers::*;
use crate::ids::QONOS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Red};

// Qo'noS: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    trk_planet(QONOS, "Qo'noS", [Black, Red])
}
