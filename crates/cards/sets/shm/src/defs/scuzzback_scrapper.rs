use crate::ids::SCUZZBACK_SCRAPPER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Scuzzback Scrapper: Wither (This deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCUZZBACK_SCRAPPER,
        "Scuzzback Scrapper",
        "{R/G}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Wither])
}
