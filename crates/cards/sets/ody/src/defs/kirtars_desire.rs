use crate::helpers::*;
use crate::ids::KIRTARS_DESIRE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kirtar's Desire: Enchant creature
// Enchanted creature can't attack.
// Threshold — Enchanted creature can't block as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KIRTARS_DESIRE,
        "Kirtar's Desire",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttack,
    }))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBlock,
        },
    ))
}
