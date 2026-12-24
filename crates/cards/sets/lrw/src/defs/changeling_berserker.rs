use crate::ids::CHANGELING_BERSERKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Changeling Berserker: Changeling (This card is every creature type.)
// Haste
// Champion a creature (When this enters, sacrifice it unless you exile another creature you control. When this leaves the battlefield, that card returns to the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANGELING_BERSERKER,
        "Changeling Berserker",
        "{3}{R}",
        &["Shapeshifter"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Haste])
    .champion(ObjectFilter::creature(), "a creature")
}
