use crate::ids::RUSTRAZOR_BUTCHER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Rustrazor Butcher: First strike
// Wither (This deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUSTRAZOR_BUTCHER,
        "Rustrazor Butcher",
        "{1}{R}",
        &["Goblin", "Warrior"],
        1,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Wither])
}
