use crate::helpers::*;
use crate::ids::RING_OF_KALONIA;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ring of Kalonia: Equipped creature has trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
// At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's green.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    upkeep_ring(
        RING_OF_KALONIA,
        "Ring of Kalonia",
        Color::Green,
        "At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's green.",
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
}
