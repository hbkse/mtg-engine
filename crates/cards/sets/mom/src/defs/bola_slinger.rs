use crate::helpers::*;
use crate::ids::BOLA_SLINGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bola Slinger: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Whenever this creature attacks, tap target artifact or creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOLA_SLINGER, "Bola Slinger", "{3}{W}", &["Cat", "Soldier"], 2, 2)
        .with_backup(
            1,
            vec![
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![TargetSpec::object(
                        artifact_or_creature().opponent_controls(),
                    )],
                    Effect::Tap(Objects::Target(0)),
                )
                .with_text(
                    "Whenever this creature attacks, tap target artifact or creature an opponent controls.",
                ),
            ],
        )
}
