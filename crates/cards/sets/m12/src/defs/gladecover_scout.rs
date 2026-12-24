use crate::ids::GLADECOVER_SCOUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Gladecover Scout: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLADECOVER_SCOUT,
        "Gladecover Scout",
        "{G}",
        &["Elf", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Hexproof])
}
