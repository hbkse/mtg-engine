use crate::helpers::*;
use crate::ids::RING_OF_THUNE;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ring of Thune: Equipped creature has vigilance. (Attacking doesn't cause it to tap.)
// At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's white.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    upkeep_ring(
        RING_OF_THUNE,
        "Ring of Thune",
        Color::White,
        "At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's white.",
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}
