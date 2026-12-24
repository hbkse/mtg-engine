use crate::helpers::*;
use crate::ids::ELVEN_RAFT_STEERER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elven Raft-Steerer: Landfall — Whenever a land you control enters, choose one —
// • Tap target creature an opponent controls.
// • Untap target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVEN_RAFT_STEERER,
        "Elven Raft-Steerer",
        "{2}{U}",
        &["Elf", "Pilot"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            landfall(),
            None,
            vec![
                (
                    vec![TargetSpec::creature().opponent_controls()],
                    Effect::Tap(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::creature().you_control()],
                    Effect::Untap(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("Landfall — Whenever a land you control enters, choose one —"),
    )
}
