use crate::ids::RELIC_SLOTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Relic Sloth: Vigilance
// Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELIC_SLOTH,
        "Relic Sloth",
        "{3}{R}{W}",
        &["Sloth", "Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
}
