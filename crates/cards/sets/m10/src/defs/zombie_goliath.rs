use crate::ids::ZOMBIE_GOLIATH;
use mtg_engine_core::card::CardDefinition;

// Zombie Goliath: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZOMBIE_GOLIATH,
        "Zombie Goliath",
        "{4}{B}",
        &["Zombie", "Giant"],
        4,
        3,
    )
}
