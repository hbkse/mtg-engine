use crate::ids::AVIAN_CHANGELING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Avian Changeling: Changeling (This card is every creature type.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVIAN_CHANGELING,
        "Avian Changeling",
        "{2}{W}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Flying])
}
