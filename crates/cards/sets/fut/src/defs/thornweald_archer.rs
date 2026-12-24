use crate::ids::THORNWEALD_ARCHER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Thornweald Archer: Reach, deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNWEALD_ARCHER,
        "Thornweald Archer",
        "{1}{G}",
        &["Elf", "Archer"],
        2,
        1,
    )
    .with_keywords(&[Reach, Deathtouch])
}
