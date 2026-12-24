use crate::ids::EXPLORERS_CACHE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Explorer's Cache: This artifact enters with two +1/+1 counters on it.
// Whenever a creature you control with a +1/+1 counter on it dies, put a +1/+1 counter on this artifact.
// {T}: Move a +1/+1 counter from this artifact onto target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXPLORERS_CACHE, "Explorer's Cache", "{1}{G}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counter(CounterKind::PlusOnePlusOne),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature you control with a +1/+1 counter on it dies, put a +1/+1 counter on this artifact."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::MoveCounters {
                    from: Objects::This,
                    to: Objects::Target(0),
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("{T}: Move a +1/+1 counter from this artifact onto target creature. Activate only as a sorcery."),
        )
}
