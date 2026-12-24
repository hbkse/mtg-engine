use crate::ids::CONSULATE_SKYGATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Consulate Skygate: Defender
// Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSULATE_SKYGATE,
        "Consulate Skygate",
        "{2}",
        &["Wall"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender, Keyword::Reach])
}
