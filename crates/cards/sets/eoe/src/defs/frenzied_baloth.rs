use crate::ids::FRENZIED_BALOTH;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Frenzied Baloth: This spell can't be countered.
// Trample, haste
// Creature spells you control can't be countered.
// Combat damage can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENZIED_BALOTH,
        "Frenzied Baloth",
        "{G}{G}",
        &["Beast"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Trample, Haste])
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().you_control().with_type(Creature),
    )))
    .with_ability(Ability::Static(
        StaticAbility::combat_damage_cant_be_prevented(),
    ))
}
