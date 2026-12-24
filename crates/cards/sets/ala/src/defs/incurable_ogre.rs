use crate::ids::INCURABLE_OGRE;
use mtg_engine_core::card::CardDefinition;

// Incurable Ogre:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INCURABLE_OGRE,
        "Incurable Ogre",
        "{3}{R}",
        &["Ogre", "Mutant"],
        5,
        1,
    )
}
