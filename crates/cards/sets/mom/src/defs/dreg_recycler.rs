use crate::helpers::*;
use crate::ids::DREG_RECYCLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Dreg Recycler: {T}, Sacrifice an artifact or creature: Each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREG_RECYCLER,
        "Dreg Recycler",
        "{1}{B}",
        &["Phyrexian", "Beast"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(artifact_or_creature().you_control()),
            ],
            vec![],
            drain(1),
        )
        .with_text("{T}, Sacrifice an artifact or creature: Each opponent loses 1 life and you gain 1 life."),
    )
}
