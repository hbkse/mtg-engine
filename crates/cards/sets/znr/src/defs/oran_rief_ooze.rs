use crate::helpers::*;
use crate::ids::ORAN_RIEF_OOZE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oran-Rief Ooze: When this creature enters, put a +1/+1 counter on target creature you control.
// Whenever this creature attacks, put a +1/+1 counter on each attacking creature with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORAN_RIEF_OOZE, "Oran-Rief Ooze", "{2}{G}", &["Ooze"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("When this creature enters, put a +1/+1 counter on target creature you control."),
        )
        .with_ability(
            Ability::when_attacks(Effect::PutCounters {
                on: Objects::Matching(
                    ObjectFilter::creature()
                        .attacking()
                        .with_counter(CounterKind::PlusOnePlusOne),
                ),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            })
            .with_text("Whenever this creature attacks, put a +1/+1 counter on each attacking creature with a +1/+1 counter on it."),
        )
}
