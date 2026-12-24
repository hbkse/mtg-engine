use crate::ids::ENDURING_BONDWARDEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Enduring Bondwarden: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// When this creature dies, put its counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDURING_BONDWARDEN,
        "Enduring Bondwarden",
        "{W}",
        &["Human", "Scout"],
        0,
        1,
    )
    .with_backup(
        1,
        vec![
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::creature().you_control()],
                Effect::PutItsCounters {
                    from: Objects::This,
                    on: Objects::Target(0),
                },
            )
            .with_text("When this creature dies, put its counters on target creature you control."),
        ],
    )
}
