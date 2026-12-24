use crate::helpers::*;
use crate::ids::JEONG_JEONGS_DESERTERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Jeong Jeong's Deserters: When this creature enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEONG_JEONGS_DESERTERS,
        "Jeong Jeong's Deserters",
        "{1}{W}",
        &["Human", "Rebel", "Ally"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
}
