use crate::helpers::*;
use crate::ids::SEEDPOD_CARETAKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seedpod Caretaker: When this creature enters, choose one —
// • Put a +1/+1 counter on target artifact or creature you control.
// • Transform target Incubator token you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEDPOD_CARETAKER,
        "Seedpod Caretaker",
        "{2}{W}",
        &["Phyrexian", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(artifact_or_creature().you_control())],
                    plus_one_counter(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .subtype("Incubator")
                            .token(true)
                            .you_control(),
                    )],
                    Effect::Transform(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on target artifact or creature you control.\n• Transform target Incubator token you control."),
    )
}
