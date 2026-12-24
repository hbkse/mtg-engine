use crate::ids::ARROGANT_VAMPIRE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Arrogant Vampire: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARROGANT_VAMPIRE,
        "Arrogant Vampire",
        "{3}{B}{B}",
        &["Vampire"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
}
