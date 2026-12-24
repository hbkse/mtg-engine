use crate::helpers::*;
use crate::ids::SERPENTS_PASS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Serpent's Pass: This land enters tapped.
// {T}: Add {U} or {B}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(SERPENTS_PASS, "Serpent's Pass", [Blue, Black])
}
