use crate::helpers::*;
use crate::ids::FOGGY_BOTTOM_SWAMP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Foggy Bottom Swamp: This land enters tapped.
// {T}: Add {B} or {G}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(FOGGY_BOTTOM_SWAMP, "Foggy Bottom Swamp", [Black, Green])
}
