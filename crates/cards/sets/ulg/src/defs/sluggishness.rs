use crate::helpers::*;
use crate::ids::SLUGGISHNESS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sluggishness: Enchant creature
// Enchanted creature can't block.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SLUGGISHNESS,
        "Sluggishness",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(aura_returns_to_hand())
}
