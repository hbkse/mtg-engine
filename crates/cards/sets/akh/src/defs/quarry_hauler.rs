use crate::ids::QUARRY_HAULER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quarry Hauler: When this creature enters, for each kind of counter on target permanent, put another counter of that kind on it or remove one from it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUARRY_HAULER, "Quarry Hauler", "{3}{G}", &["Camel"], 4, 3).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::AnotherCounterOfEachKind { target: 0, or_remove: true },
        )
        .with_text("When this creature enters, for each kind of counter on target permanent, put another counter of that kind on it or remove one from it."),
    )
}
