use crate::helpers::*;
use crate::ids::JADE_BEARER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jade Bearer: When this creature enters, put a +1/+1 counter on another target Merfolk you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADE_BEARER,
        "Jade Bearer",
        "{G}",
        &["Merfolk", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Merfolk")
                    .you_control()
                    .other(),
            )],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on another target Merfolk you control.",
        ),
    )
}
