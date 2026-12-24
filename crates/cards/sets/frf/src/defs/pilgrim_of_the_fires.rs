use crate::ids::PILGRIM_OF_THE_FIRES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Pilgrim of the Fires: First strike, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PILGRIM_OF_THE_FIRES,
        "Pilgrim of the Fires",
        "{7}",
        &["Golem"],
        6,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::FirstStrike, Keyword::Trample])
}
