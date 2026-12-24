use crate::ids::CHANGELING_SENTINEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Changeling Sentinel: Changeling (This card is every creature type.)
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANGELING_SENTINEL,
        "Changeling Sentinel",
        "{3}{W}",
        &["Shapeshifter"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Vigilance])
}
