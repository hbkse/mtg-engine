use crate::ids::CRAWLING_FILTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Crawling Filth: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Soulshift 5 (When this creature dies, you may return target Spirit card with mana value 5 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAWLING_FILTH,
        "Crawling Filth",
        "{5}{B}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(Ability::soulshift(5))
}
