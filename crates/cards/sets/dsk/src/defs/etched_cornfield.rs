use crate::helpers::*;
use crate::ids::ETCHED_CORNFIELD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, White};

// Etched Cornfield: This land enters tapped unless a player has 13 or less life.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    thirteen_life_land(ETCHED_CORNFIELD, "Etched Cornfield", [Green, White])
}
