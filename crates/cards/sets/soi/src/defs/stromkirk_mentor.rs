use crate::helpers::*;
use crate::ids::STROMKIRK_MENTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stromkirk Mentor: When this creature enters, put a +1/+1 counter on another target Vampire you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STROMKIRK_MENTOR,
        "Stromkirk Mentor",
        "{3}{B}",
        &["Vampire", "Soldier"],
        4,
        2,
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
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on another target Vampire you control.",
        ),
    )
}
