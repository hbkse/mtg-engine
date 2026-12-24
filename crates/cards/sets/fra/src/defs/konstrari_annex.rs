use crate::helpers::*;
use crate::ids::KONSTRARI_ANNEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Konstrari Annex: This land enters tapped unless you control a planeswalker. {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    planeswalker_land(KONSTRARI_ANNEX, "Konstrari Annex", [Red, Green])
}
