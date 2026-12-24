use crate::ids::BLISTERING_BARRIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Blistering Barrier: Defender (This creature can't attack.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLISTERING_BARRIER,
        "Blistering Barrier",
        "{2}{R}",
        &["Wall"],
        5,
        2,
    )
    .with_keywords(&[Keyword::Defender])
}
