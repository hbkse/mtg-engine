use crate::helpers::*;
use crate::ids::BACKUP_AGENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Backup Agent: When this creature enters, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BACKUP_AGENT,
        "Backup Agent",
        "{1}{W}",
        &["Human", "Citizen"],
        1,
        1,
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
