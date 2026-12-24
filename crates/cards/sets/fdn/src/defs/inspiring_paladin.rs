use crate::helpers::*;
use crate::ids::INSPIRING_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Inspiring Paladin: During your turn, this creature has first strike. During your turn, creatures you control with +1/+1 counters on them have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRING_PALADIN,
        "Inspiring Paladin",
        "{2}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(FirstStrike)),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            ability: Box::new(Ability::Keyword(FirstStrike)),
        },
    ))
}
