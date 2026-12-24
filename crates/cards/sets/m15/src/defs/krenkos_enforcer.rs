use crate::ids::KRENKOS_ENFORCER;
use mtg_engine_core::ability::Keyword::Intimidate;
use mtg_engine_core::card::CardDefinition;

// Krenko's Enforcer: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRENKOS_ENFORCER,
        "Krenko's Enforcer",
        "{1}{R}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Intimidate])
}
