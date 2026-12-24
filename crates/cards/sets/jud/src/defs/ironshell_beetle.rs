use crate::helpers::*;
use crate::ids::IRONSHELL_BEETLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Ironshell Beetle: When this creature enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONSHELL_BEETLE,
        "Ironshell Beetle",
        "{1}{G}",
        &["Insect"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
}
