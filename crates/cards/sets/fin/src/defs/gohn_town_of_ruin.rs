use crate::helpers::*;
use crate::ids::GOHN_TOWN_OF_RUIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Green};

// Gohn, Town of Ruin: This land enters tapped.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    town(GOHN_TOWN_OF_RUIN, "Gohn, Town of Ruin", [Black, Green])
}
