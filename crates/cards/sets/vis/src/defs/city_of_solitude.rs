use crate::ids::CITY_OF_SOLITUDE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// City of Solitude: Players can cast spells and activate abilities only during their own turns.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CITY_OF_SOLITUDE, "City of Solitude", "{2}{G}")
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::CantCast {
                spells: ObjectFilter::spell(),
                casters: Who::Opponent,
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any))
                .only_by(Who::Opponent),
        ))
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            StaticAbility::CantCast {
                spells: ObjectFilter::spell(),
                casters: Who::You,
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any))
                .only_by(Who::You),
        ))
}
