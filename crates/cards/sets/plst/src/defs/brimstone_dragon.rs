use crate::ids::BRIMSTONE_DRAGON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Brimstone Dragon: Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIMSTONE_DRAGON,
        "Brimstone Dragon",
        "{6}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
}
