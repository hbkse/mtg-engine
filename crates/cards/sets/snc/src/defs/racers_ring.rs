use crate::helpers::*;
use crate::ids::RACERS_RING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Racers' Ring: This land enters tapped.
// {T}: Add {R} or {G}.
// {2}{R}{G}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual_for(RACERS_RING, "Racers' Ring", [Red, Green], "{2}{R}{G}")
}
