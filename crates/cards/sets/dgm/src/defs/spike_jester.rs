use crate::ids::SPIKE_JESTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Spike Jester: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKE_JESTER,
        "Spike Jester",
        "{B}{R}",
        &["Goblin", "Warrior"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Haste])
}
