use crate::helpers::*;
use crate::ids::BOILING_ROCK_PRISON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Boiling Rock Prison: This land enters tapped.
// {T}: Add {B} or {R}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(BOILING_ROCK_PRISON, "Boiling Rock Prison", [Black, Red])
}
