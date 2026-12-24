use crate::ids::GRIEF_TYRANT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grief Tyrant: This creature enters with four -1/-1 counters on it.
// When this creature dies, put a -1/-1 counter on target creature for each -1/-1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIEF_TYRANT, "Grief Tyrant", "{5}{B/R}", &["Horror"], 8, 8)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(4),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::creature()],
                // Last known information: the counters it had when it died.
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::MinusOneMinusOne),
                    },
                },
            )
            .with_text("When this creature dies, put a -1/-1 counter on target creature for each -1/-1 counter on this creature."),
        )
}
