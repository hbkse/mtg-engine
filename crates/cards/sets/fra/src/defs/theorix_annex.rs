use crate::helpers::*;
use crate::ids::THEORIX_ANNEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Theorix Annex: This land enters tapped unless you control a planeswalker. {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    planeswalker_land(THEORIX_ANNEX, "Theorix Annex", [Blue, Black])
}
