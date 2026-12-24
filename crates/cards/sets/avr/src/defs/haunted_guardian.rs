use crate::ids::HAUNTED_GUARDIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Haunted Guardian: Defender, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAUNTED_GUARDIAN,
        "Haunted Guardian",
        "{2}",
        &["Construct"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender, Keyword::FirstStrike])
}
