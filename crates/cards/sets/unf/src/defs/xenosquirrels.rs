use crate::helpers::*;
use crate::ids::XENOSQUIRRELS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mechanics::dice::RollChange;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Xenosquirrels: This creature enters with two +1/+1 counters on it.
// After you roll a die, you may remove a +1/+1 counter from this creature. If you do, increase or decrease the result by 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        XENOSQUIRRELS,
        "Xenosquirrels",
        "{1}{B}",
        &["Alien", "Squirrel"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    // Rules 706.2a-b.
    .with_ability(Ability::Static(StaticAbility::ChangesRolls {
        sides: None,
        change: RollChange::IncreaseOrDecrease(1),
        cost: Some(Cost::RemoveCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: 1,
        }),
        once_each_turn: false,
    }))
}
