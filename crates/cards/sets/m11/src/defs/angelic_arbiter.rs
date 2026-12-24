use crate::helpers::*;
use crate::ids::ANGELIC_ARBITER;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Angelic Arbiter: Flying
// Each opponent who cast a spell this turn can't attack with creatures.
// Each opponent who attacked with a creature this turn can't cast spells.
// (Two players: "each opponent who ..." is the opponent, while the
// condition holds.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELIC_ARBITER,
        "Angelic Arbiter",
        "{5}{W}{W}",
        &["Angel"],
        5,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::as_long_as(
        Condition::happened_this_turn(EventFilter::cast(Who::Opponent, ObjectFilter::spell())),
        StaticAbility::Restriction {
            filter: opponents_creatures(),
            restriction: Restriction::CantAttack,
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::happened_this_turn(EventFilter::attacked(Who::Opponent)),
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
}
