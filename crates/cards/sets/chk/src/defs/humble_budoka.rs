use crate::ids::HUMBLE_BUDOKA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Humble Budoka: Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUMBLE_BUDOKA,
        "Humble Budoka",
        "{1}{G}",
        &["Human", "Monk"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Shroud])
}
