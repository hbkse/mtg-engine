use crate::ids::SCARWOOD_GOBLINS;
use mtg_engine_core::card::CardDefinition;

// Scarwood Goblins
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARWOOD_GOBLINS,
        "Scarwood Goblins",
        "{R}{G}",
        &["Goblin"],
        2,
        2,
    )
}
