use crate::ids::GOBLIN_SKY_RAIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goblin Sky Raider: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SKY_RAIDER,
        "Goblin Sky Raider",
        "{2}{R}",
        &["Goblin", "Warrior"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
}
