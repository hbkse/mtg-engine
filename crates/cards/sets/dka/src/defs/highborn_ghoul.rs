use crate::ids::HIGHBORN_GHOUL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Highborn Ghoul: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGHBORN_GHOUL,
        "Highborn Ghoul",
        "{B}{B}",
        &["Zombie"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Intimidate])
}
