use crate::ids::SABERTOOTH_WYVERN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sabertooth Wyvern: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SABERTOOTH_WYVERN,
        "Sabertooth Wyvern",
        "{4}{R}",
        &["Drake"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
}
