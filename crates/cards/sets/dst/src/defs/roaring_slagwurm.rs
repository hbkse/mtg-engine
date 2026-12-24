use crate::helpers::*;
use crate::ids::ROARING_SLAGWURM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Roaring Slagwurm: Whenever this creature attacks, tap all artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROARING_SLAGWURM,
        "Roaring Slagwurm",
        "{5}{G}{G}",
        &["Wurm"],
        6,
        4,
    )
    .with_ability(
        Ability::when_attacks(Effect::Tap(Objects::Matching(artifact())))
            .with_text("Whenever this creature attacks, tap all artifacts."),
    )
}
