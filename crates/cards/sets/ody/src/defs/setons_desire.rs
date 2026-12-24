use crate::helpers::*;
use crate::ids::SETONS_DESIRE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Seton's Desire: Enchant creature
// Enchanted creature gets +2/+2.
// Threshold — As long as there are seven or more cards in your graveyard, all creatures able to block enchanted creature do so.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SETONS_DESIRE,
        "Seton's Desire",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::AllAbleToBlockDoSo,
        },
    ))
}
