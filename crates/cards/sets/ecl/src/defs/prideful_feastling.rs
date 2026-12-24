use crate::ids::PRIDEFUL_FEASTLING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Prideful Feastling: Changeling (This card is every creature type.)
// Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIDEFUL_FEASTLING,
        "Prideful Feastling",
        "{2}{W/B}",
        &["Shapeshifter"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Lifelink])
}
