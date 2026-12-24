use crate::ids::WILDWOOD_PATROL;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;

// Wildwood Patrol: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDWOOD_PATROL,
        "Wildwood Patrol",
        "{2}{G}",
        &["Centaur", "Scout"],
        4,
        2,
    )
    .with_keywords(&[Trample])
}
