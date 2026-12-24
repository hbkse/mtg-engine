use crate::helpers::*;
use crate::ids::VIGORBLOOM_ANNEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Vigorbloom Annex: This land enters tapped unless you control a planeswalker. {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    planeswalker_land(VIGORBLOOM_ANNEX, "Vigorbloom Annex", [Green, White])
}
