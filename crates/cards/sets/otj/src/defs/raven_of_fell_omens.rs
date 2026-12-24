use crate::helpers::*;
use crate::ids::RAVEN_OF_FELL_OMENS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Raven of Fell Omens: Flying
// Whenever you commit a crime, each opponent loses 1 life and you gain 1 life. This ability triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVEN_OF_FELL_OMENS,
        "Raven of Fell Omens",
        "{1}{B}",
        &["Bird"],
        1,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_once_per_turn(Trigger::commits_crime(Who::You), vec![], drain(1))
            .with_text("Whenever you commit a crime, each opponent loses 1 life and you gain 1 life. This ability triggers only once each turn."),
    )
}
