use crate::ids::ZHAO_THE_SEETHING_FLAME;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zhao, the Seething Flame: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHAO_THE_SEETHING_FLAME,
        "Zhao, the Seething Flame",
        "{4}{R}",
        &["Human", "Soldier"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
}
