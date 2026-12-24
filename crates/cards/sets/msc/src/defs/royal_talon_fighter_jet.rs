use crate::helpers::*;
use crate::ids::ROYAL_TALON_FIGHTER_JET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Royal Talon Fighter Jet: Flying
// This Vehicle enters with X +1/+1 counters on it.
// Whenever this Vehicle enters or attacks, create a number of 1/1 white Soldier creature tokens equal to the number of +1/+1 counters on it.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        ROYAL_TALON_FIGHTER_JET,
        "Royal Talon Fighter Jet",
        "{X}{W}{W}",
    )
    .with_subtypes(&["Vehicle"])
    .with_pt(1, 1)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("msc", token_ids::SOLDIER_1_1_WHITE),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            ),
        )
        .with_text("Whenever this Vehicle enters or attacks, create a number of 1/1 white Soldier creature tokens equal to the number of +1/+1 counters on it."),
    )
    .with_ability(Ability::crew(2))
}
