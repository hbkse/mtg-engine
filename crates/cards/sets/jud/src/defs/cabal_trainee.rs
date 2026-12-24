use crate::ids::CABAL_TRAINEE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Cabal Trainee: Sacrifice this creature: Target creature gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CABAL_TRAINEE,
        "Cabal Trainee",
        "{B}",
        &["Human", "Minion"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, 0),
        )
        .with_text("Sacrifice this creature: Target creature gets -2/-0 until end of turn."),
    )
}
