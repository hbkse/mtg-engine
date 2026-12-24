use crate::ids::RAZOR_SWINE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Razor Swine: First strike
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZOR_SWINE,
        "Razor Swine",
        "{2}{R}",
        &["Phyrexian", "Boar"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Infect])
}
