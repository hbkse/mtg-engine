use crate::helpers::*;
use crate::ids::SNEERING_SHADEWRITER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Sneering Shadewriter: Flying
// When this creature enters, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNEERING_SHADEWRITER,
        "Sneering Shadewriter",
        "{4}{B}",
        &["Vampire", "Warlock"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(drain(2)).with_text(
            "When this creature enters, each opponent loses 2 life and you gain 2 life.",
        ),
    )
}
