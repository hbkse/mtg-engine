use crate::ids::MARSH_GOBLINS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Marsh Goblins: Swampwalk
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARSH_GOBLINS, "Marsh Goblins", "{B}{R}", &["Goblin"], 1, 1)
        .with_keywords(&[Keyword::Swampwalk])
}
