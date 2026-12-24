use crate::ids::VENOMOUS_CHANGELING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Venomous Changeling: Changeling (This card is every creature type.)
// Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOMOUS_CHANGELING,
        "Venomous Changeling",
        "{2}{B}",
        &["Shapeshifter"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Deathtouch])
}
