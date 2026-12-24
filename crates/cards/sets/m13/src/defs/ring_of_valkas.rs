use crate::helpers::*;
use crate::ids::RING_OF_VALKAS;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ring of Valkas: Equipped creature has haste. (It can attack and {T} no matter when it came under your control.)
// At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's red.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    upkeep_ring(
        RING_OF_VALKAS,
        "Ring of Valkas",
        Color::Red,
        "At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's red.",
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
}
