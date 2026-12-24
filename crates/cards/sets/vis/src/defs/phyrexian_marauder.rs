use crate::helpers::*;
use crate::ids::PHYREXIAN_MARAUDER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Marauder: This creature enters with X +1/+1 counters on it.
// This creature can't block.
// This creature can't attack unless you pay {1} for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_MARAUDER,
        "Phyrexian Marauder",
        "{X}",
        &["Phyrexian", "Construct"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(ObjectFilter::attached_self(), Who::Any, cost("{X}"))
            .or_planeswalkers()
            .with_x_is(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            }),
    ))
}
