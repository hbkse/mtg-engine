use crate::ids::QUICKSILVER_PIETRO_MAXIMOFF;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;

// Quicksilver, Pietro Maximoff: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKSILVER_PIETRO_MAXIMOFF,
        "Quicksilver, Pietro Maximoff",
        "{2}{R}",
        &["Mutant", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Haste])
}
