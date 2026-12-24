use crate::helpers::*;
use crate::ids::LAKESIDE_SHACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green};

// Lakeside Shack: This land enters tapped unless a player has 13 or less life.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    thirteen_life_land(LAKESIDE_SHACK, "Lakeside Shack", [Green, Blue])
}
