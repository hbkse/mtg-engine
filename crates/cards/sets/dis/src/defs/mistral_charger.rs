use crate::ids::MISTRAL_CHARGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mistral Charger: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTRAL_CHARGER,
        "Mistral Charger",
        "{1}{W}",
        &["Pegasus"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
}
