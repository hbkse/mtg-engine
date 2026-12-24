use crate::ids::CULTBRAND_CINDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Cultbrand Cinder: When this creature enters, put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CULTBRAND_CINDER,
        "Cultbrand Cinder",
        "{4}{B/R}",
        &["Elemental", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters, put a -1/-1 counter on target creature."),
    )
}
