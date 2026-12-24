use crate::helpers::*;
use crate::ids::STRANGLED_CEMETERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Green};

// Strangled Cemetery: This land enters tapped unless a player has 13 or less life.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    thirteen_life_land(STRANGLED_CEMETERY, "Strangled Cemetery", [Black, Green])
}
