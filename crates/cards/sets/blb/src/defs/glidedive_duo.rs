use crate::helpers::*;
use crate::ids::GLIDEDIVE_DUO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Glidedive Duo: Flying
// When this creature enters, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLIDEDIVE_DUO,
        "Glidedive Duo",
        "{4}{B}",
        &["Bat", "Lizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(drain(2)).with_text(
            "When this creature enters, each opponent loses 2 life and you gain 2 life.",
        ),
    )
}
