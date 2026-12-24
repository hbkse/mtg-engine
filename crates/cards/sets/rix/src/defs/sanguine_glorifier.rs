use crate::helpers::*;
use crate::ids::SANGUINE_GLORIFIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sanguine Glorifier: When this creature enters, put a +1/+1 counter on another target Vampire you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANGUINE_GLORIFIER,
        "Sanguine Glorifier",
        "{3}{W}",
        &["Vampire", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Vampire")
                    .you_control()
                    .other(),
            )],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on another target Vampire you control.",
        ),
    )
}
