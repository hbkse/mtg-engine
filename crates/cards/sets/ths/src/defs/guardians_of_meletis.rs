use crate::ids::GUARDIANS_OF_MELETIS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Guardians of Meletis: Defender (This creature can't attack.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIANS_OF_MELETIS,
        "Guardians of Meletis",
        "{3}",
        &["Golem"],
        0,
        6,
    )
    .also_type(Artifact)
    .with_keywords(&[Defender])
}
