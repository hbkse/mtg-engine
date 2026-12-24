use crate::helpers::*;
use crate::ids::UNDERGROWTH_STADIUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Undergrowth Stadium: This land enters tapped unless you have two or more opponents.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    two_opponents_land(UNDERGROWTH_STADIUM, "Undergrowth Stadium", [Black, Green])
}
