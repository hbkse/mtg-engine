use crate::ids::KRAUL_RAIDER;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;

// Kraul Raider: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAUL_RAIDER,
        "Kraul Raider",
        "{2}{B}",
        &["Insect", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Menace])
}
