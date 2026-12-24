use crate::helpers::*;
use crate::ids::WILL_RIKER_ASSUMING_COMMAND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Will Riker, Assuming Command: When Will Riker enters, put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILL_RIKER_ASSUMING_COMMAND,
        "Will Riker, Assuming Command",
        "{4}{W}",
        &["Human", "Officer"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            plus_counter(0),
        )
        .with_text(
            "When Will Riker enters, put a +1/+1 counter on another target creature you control.",
        ),
    )
}
