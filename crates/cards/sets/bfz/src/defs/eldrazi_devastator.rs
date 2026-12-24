use crate::ids::ELDRAZI_DEVASTATOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Eldrazi Devastator: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDRAZI_DEVASTATOR,
        "Eldrazi Devastator",
        "{8}",
        &["Eldrazi"],
        8,
        9,
    )
    .with_keywords(&[Keyword::Trample])
}
