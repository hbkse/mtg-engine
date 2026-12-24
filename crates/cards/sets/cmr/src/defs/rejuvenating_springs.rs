use crate::helpers::*;
use crate::ids::REJUVENATING_SPRINGS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Rejuvenating Springs: This land enters tapped unless you have two or more opponents.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    two_opponents_land(REJUVENATING_SPRINGS, "Rejuvenating Springs", [Green, Blue])
}
