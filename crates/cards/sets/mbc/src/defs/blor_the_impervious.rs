use crate::helpers::*;
use crate::ids::BLOR_THE_IMPERVIOUS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Blor the Impervious: Trample, hexproof, indestructible
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOR_THE_IMPERVIOUS,
        "Blor the Impervious",
        "{3}{G}{G}",
        &["Frog", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample, Keyword::Hexproof, Keyword::Indestructible])
}
