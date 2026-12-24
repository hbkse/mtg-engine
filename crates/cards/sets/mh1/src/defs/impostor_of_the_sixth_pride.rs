use crate::ids::IMPOSTOR_OF_THE_SIXTH_PRIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Impostor of the Sixth Pride: Changeling (This card is every creature type.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPOSTOR_OF_THE_SIXTH_PRIDE,
        "Impostor of the Sixth Pride",
        "{1}{W}",
        &["Shapeshifter"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Changeling])
}
