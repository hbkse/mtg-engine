use crate::ids::CUSTODIAN_OF_THE_TROVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Custodian of the Trove: Defender
// This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUSTODIAN_OF_THE_TROVE,
        "Custodian of the Trove",
        "{3}",
        &["Golem"],
        2,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::enters_tapped())
}
