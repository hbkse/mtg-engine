use crate::helpers::*;
use crate::ids::OMASHU_CITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Omashu City: This land enters tapped.
// {T}: Add {R} or {G}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(OMASHU_CITY, "Omashu City", [Red, Green])
}
