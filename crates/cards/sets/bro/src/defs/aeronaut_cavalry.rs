use crate::helpers::*;
use crate::ids::AERONAUT_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aeronaut Cavalry: Flying
// When this creature enters, put a +1/+1 counter on another target Soldier you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERONAUT_CAVALRY,
        "Aeronaut Cavalry",
        "{4}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Soldier")
                    .you_control()
                    .other(),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on another target Soldier you control.",
        ),
    )
}
