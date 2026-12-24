use crate::ids::CHANGELING_TITAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Changeling Titan: Changeling (This card is every creature type.)
// Champion a creature (When this enters, sacrifice it unless you exile another creature you control. When this leaves the battlefield, that card returns to the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANGELING_TITAN,
        "Changeling Titan",
        "{4}{G}",
        &["Shapeshifter"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Changeling])
    .champion(ObjectFilter::creature(), "a creature")
}
