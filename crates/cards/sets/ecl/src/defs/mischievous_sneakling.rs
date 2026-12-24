use crate::ids::MISCHIEVOUS_SNEAKLING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mischievous Sneakling: Changeling (This card is every creature type.)
// Flash
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISCHIEVOUS_SNEAKLING,
        "Mischievous Sneakling",
        "{1}{U/B}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Flash])
}
