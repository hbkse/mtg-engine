use crate::ids::THALIA_THE_SURVIVOR;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Thalia, the Survivor: Lifelink
// Noncreature spells your opponents cast cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALIA_THE_SURVIVOR,
        "Thalia, the Survivor",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell().not_type(Creature).opponent_controls(),
        amount: 1,
    }))
}
