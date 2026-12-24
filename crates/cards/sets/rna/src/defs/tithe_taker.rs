use crate::ids::TITHE_TAKER;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Tithe Taker: During your turn, spells your opponents cast cost {1} more to cast and abilities your opponents activate cost {1} more to activate unless they're mana abilities.
// Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITHE_TAKER,
        "Tithe Taker",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().controlled_by(ControllerFilter::Opponent),
            amount: 1,
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::activation_cost_increase(ObjectFilter::in_zone(FilterZone::Any), "{1}")
            .unless_mana_abilities()
            .activated_by(Who::Opponent),
    ))
    .with_ability(Ability::afterlife(1))
}
