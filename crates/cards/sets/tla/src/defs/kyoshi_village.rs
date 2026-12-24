use crate::helpers::*;
use crate::ids::KYOSHI_VILLAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Kyoshi Village: This land enters tapped.
// {T}: Add {G} or {W}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(KYOSHI_VILLAGE, "Kyoshi Village", [Green, White])
}
