use crate::helpers::*;
use crate::ids::UNIVERSITY_CAMPUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// University Campus: This land enters tapped.
// {T}: Add {W} or {U}.
// {4}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(UNIVERSITY_CAMPUS, "University Campus", [White, Blue], "{4}")
}
