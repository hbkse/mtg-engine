use crate::ids::FELIDAR_SAVIOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Felidar Savior: Lifelink. When this creature enters, put a +1/+1 counter on each of up to two other target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELIDAR_SAVIOR,
        "Felidar Savior",
        "{3}{W}",
        &["Cat", "Beast"],
        2,
        3,
    )
    .with_keywords(&[Lifelink])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![
            TargetSpec::creature().you_control().other().optional(),
            TargetSpec::creature().you_control().other().optional(),
        ],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
            Effect::PutCounters {
                on: Objects::Target(1),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    ).with_text("When this creature enters, put a +1/+1 counter on each of up to two other target creatures you control."))
}
