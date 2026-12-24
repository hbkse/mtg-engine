use crate::ids::GANGLY_STOMPLING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Gangly Stompling: Changeling (This card is every creature type.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANGLY_STOMPLING,
        "Gangly Stompling",
        "{2}{R/G}",
        &["Shapeshifter"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Trample])
}
