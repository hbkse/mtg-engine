use crate::ids::OGRE_WARRIOR;
use mtg_engine_core::card::CardDefinition;

// Ogre Warrior: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_WARRIOR,
        "Ogre Warrior",
        "{3}{R}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
}
