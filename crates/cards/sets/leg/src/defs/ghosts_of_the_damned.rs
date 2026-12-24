use crate::ids::GHOSTS_OF_THE_DAMNED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ghosts of the Damned: {T}: Target creature gets -1/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOSTS_OF_THE_DAMNED,
        "Ghosts of the Damned",
        "{1}{B}{B}",
        &["Spirit"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, 0),
        )
        .with_text("{T}: Target creature gets -1/-0 until end of turn."),
    )
}
