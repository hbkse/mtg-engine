use crate::ids::FEROZS_BAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Feroz's Ban: Creature spells cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FEROZS_BAN, "Feroz's Ban", "{6}").with_ability(Ability::Static(
        StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            amount: 2,
        },
    ))
}
