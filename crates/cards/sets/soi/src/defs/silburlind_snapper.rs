use crate::helpers::*;
use crate::ids::SILBURLIND_SNAPPER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Silburlind Snapper: This creature can't attack unless you've cast a noncreature spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILBURLIND_SNAPPER,
        "Silburlind Snapper",
        "{5}{U}",
        &["Turtle"],
        6,
        6,
    )
    // Rule 508.1c: a restriction while no noncreature spell was cast.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::happened_this_turn(EventFilter::cast(
            Who::You,
            noncreature_spell(),
        )))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
}
