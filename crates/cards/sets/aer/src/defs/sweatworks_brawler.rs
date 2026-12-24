use crate::ids::SWEATWORKS_BRAWLER;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;

// Sweatworks Brawler: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Menace
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWEATWORKS_BRAWLER,
        "Sweatworks Brawler",
        "{3}{R}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .with_ability(Ability::improvise())
    .with_keywords(&[Menace])
}
