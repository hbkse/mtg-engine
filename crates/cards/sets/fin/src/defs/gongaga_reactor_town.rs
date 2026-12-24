use crate::helpers::*;
use crate::ids::GONGAGA_REACTOR_TOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, Red};

// Gongaga, Reactor Town: This land enters tapped.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    town(GONGAGA_REACTOR_TOWN, "Gongaga, Reactor Town", [Red, Green])
}
