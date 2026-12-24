use crate::ids::PITILESS_GORGON;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;

// Pitiless Gorgon: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PITILESS_GORGON,
        "Pitiless Gorgon",
        "{1}{B/G}{B/G}",
        &["Gorgon"],
        2,
        2,
    )
    .with_keywords(&[Deathtouch])
}
