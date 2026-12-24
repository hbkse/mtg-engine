use crate::ids::SCATHE_ZOMBIES;
use mtg_engine_core::card::CardDefinition;

// Scathe Zombies: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCATHE_ZOMBIES,
        "Scathe Zombies",
        "{2}{B}",
        &["Zombie"],
        2,
        2,
    )
}
