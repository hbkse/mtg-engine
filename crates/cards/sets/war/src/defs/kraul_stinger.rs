use crate::ids::KRAUL_STINGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kraul Stinger: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAUL_STINGER,
        "Kraul Stinger",
        "{2}{G}",
        &["Insect", "Assassin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
}
