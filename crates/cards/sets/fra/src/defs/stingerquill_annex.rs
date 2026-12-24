use crate::helpers::*;
use crate::ids::STINGERQUILL_ANNEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Stingerquill Annex: This land enters tapped unless you control a planeswalker. {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    planeswalker_land(STINGERQUILL_ANNEX, "Stingerquill Annex", [Black, Red])
}
