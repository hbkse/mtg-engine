use crate::ids::ELVISH_ARCHERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Elvish Archers: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_ARCHERS,
        "Elvish Archers",
        "{1}{G}",
        &["Elf", "Archer"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
}
