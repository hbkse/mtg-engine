use crate::helpers::*;
use crate::ids::ACOLYTE_OF_ACLAZOTZ;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Acolyte of Aclazotz: {T}, Sacrifice another creature or artifact: Each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACOLYTE_OF_ACLAZOTZ,
        "Acolyte of Aclazotz",
        "{2}{B}",
        &["Vampire", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(artifact_or_creature().you_control().other()),
            ],
            vec![],
            drain(1),
        )
        .with_text("{T}, Sacrifice another creature or artifact: Each opponent loses 1 life and you gain 1 life."),
    )
}
