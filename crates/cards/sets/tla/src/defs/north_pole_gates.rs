use crate::helpers::*;
use crate::ids::NORTH_POLE_GATES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// North Pole Gates: This land enters tapped.
// {T}: Add {W} or {U}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(NORTH_POLE_GATES, "North Pole Gates", [White, Blue])
}
