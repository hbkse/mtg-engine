use crate::helpers::*;
use crate::ids::PECULIAR_LIGHTHOUSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Red};

// Peculiar Lighthouse: This land enters tapped unless a player has 13 or less life.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    thirteen_life_land(PECULIAR_LIGHTHOUSE, "Peculiar Lighthouse", [Blue, Red])
}
