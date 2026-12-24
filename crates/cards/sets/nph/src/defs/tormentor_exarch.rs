use crate::ids::TORMENTOR_EXARCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tormentor Exarch: When this creature enters, choose one —
// • Target creature gets +2/+0 until end of turn.
// • Target creature gets -0/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORMENTOR_EXARCH,
        "Tormentor Exarch",
        "{3}{R}",
        &["Phyrexian", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![TargetSpec::creature()], Effect::pump(0, 2, 0)),
                (vec![TargetSpec::creature()], Effect::pump(0, 0, -2)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Target creature gets +2/+0 until end of turn.\n• Target creature gets -0/-2 until end of turn."),
    )
}
