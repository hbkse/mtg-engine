use crate::ids::SELFLESS_POLICE_CAPTAIN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Selfless Police Captain: This creature enters with a +1/+1 counter on it.
// When this creature leaves the battlefield, put its +1/+1 counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELFLESS_POLICE_CAPTAIN,
        "Selfless Police Captain",
        "{1}{W}",
        &["Human", "Detective"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![TargetSpec::creature().you_control()],
            // Rule 122.8: the counters it had as it last existed.
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
        )
        .with_text("When this creature leaves the battlefield, put its +1/+1 counters on target creature you control."),
    )
}
