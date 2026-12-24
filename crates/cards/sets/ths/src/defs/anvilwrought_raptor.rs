use crate::ids::ANVILWROUGHT_RAPTOR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};

// Anvilwrought Raptor: Flying
// First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANVILWROUGHT_RAPTOR,
        "Anvilwrought Raptor",
        "{4}",
        &["Bird"],
        2,
        1,
    )
    .also_type(Artifact)
    .with_keywords(&[Flying, FirstStrike])
}
