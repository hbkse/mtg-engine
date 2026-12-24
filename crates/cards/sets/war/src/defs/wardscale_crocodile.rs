use crate::ids::WARDSCALE_CROCODILE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wardscale Crocodile: Hexproof
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARDSCALE_CROCODILE,
        "Wardscale Crocodile",
        "{4}{G}",
        &["Crocodile"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Hexproof])
}
