use crate::helpers::*;
use crate::ids::SKIRMISH_RHINO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Skirmish Rhino: Trample
// When this creature enters, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRMISH_RHINO,
        "Skirmish Rhino",
        "{W}{B}{G}",
        &["Rhino"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(drain(2)).with_text(
            "When this creature enters, each opponent loses 2 life and you gain 2 life.",
        ),
    )
}
