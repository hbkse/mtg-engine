use crate::helpers::*;
use crate::ids::MEDITATION_POOLS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Meditation Pools: This land enters tapped.
// {T}: Add {G} or {U}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(MEDITATION_POOLS, "Meditation Pools", [Green, Blue])
}
