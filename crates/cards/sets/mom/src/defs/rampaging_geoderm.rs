use crate::ids::RAMPAGING_GEODERM;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Trample},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rampaging Geoderm: Trample, haste
// Whenever you attack, target attacking creature gets +1/+1 until end of turn. If it's attacking a battle, put a +1/+1 counter on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_GEODERM,
        "Rampaging Geoderm",
        "{2}{R}{G}",
        &["Dinosaur", "Beast"],
        3,
        3,
    )
    .with_keywords(&[Trample, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().attacking_battle(),
                },
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                },
                Effect::pump(0, 1, 1),
            ),
        )
        .with_text("Whenever you attack, target attacking creature gets +1/+1 until end of turn. If it's attacking a battle, put a +1/+1 counter on it instead."),
    )
}
