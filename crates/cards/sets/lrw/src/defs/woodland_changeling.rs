use crate::ids::WOODLAND_CHANGELING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Woodland Changeling: Changeling (This card is every creature type.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_CHANGELING,
        "Woodland Changeling",
        "{1}{G}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Changeling])
}
