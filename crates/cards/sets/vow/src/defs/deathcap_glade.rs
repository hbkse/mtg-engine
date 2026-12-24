use crate::helpers::*;
use crate::ids::DEATHCAP_GLADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Deathcap Glade: This land enters tapped unless you control two or more other lands.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    slow_land(DEATHCAP_GLADE, "Deathcap Glade", [Black, Green])
}
