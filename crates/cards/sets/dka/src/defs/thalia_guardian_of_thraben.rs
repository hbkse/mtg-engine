use crate::ids::THALIA_GUARDIAN_OF_THRABEN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Thalia, Guardian of Thraben: First strike. Noncreature spells cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALIA_GUARDIAN_OF_THRABEN,
        "Thalia, Guardian of Thraben",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell().not_type(CardType::Creature),
        amount: 1,
    }))
}
