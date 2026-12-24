use crate::ids::GOBLIN_MOUNTAINEER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goblin Mountaineer: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_MOUNTAINEER,
        "Goblin Mountaineer",
        "{R}",
        &["Goblin", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Mountainwalk])
}
