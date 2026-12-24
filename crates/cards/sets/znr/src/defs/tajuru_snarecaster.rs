use crate::ids::TAJURU_SNARECASTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Tajuru Snarecaster: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAJURU_SNARECASTER,
        "Tajuru Snarecaster",
        "{2}{G}",
        &["Elf", "Rogue"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
}
