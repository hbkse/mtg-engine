use crate::ids::SPELLBREAKER_BEHEMOTH;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Spellbreaker Behemoth: This spell can't be countered.
// Creature spells you control with power 5 or greater can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLBREAKER_BEHEMOTH,
        "Spellbreaker Behemoth",
        "{1}{R}{G}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .you_control()
            .min_power(5),
    )))
}
