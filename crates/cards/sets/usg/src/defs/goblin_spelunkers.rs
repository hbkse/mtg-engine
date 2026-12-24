use crate::ids::GOBLIN_SPELUNKERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goblin Spelunkers: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SPELUNKERS,
        "Goblin Spelunkers",
        "{2}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Mountainwalk])
}
