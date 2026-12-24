use crate::ids::FROST_OGRE;
use mtg_engine_core::card::CardDefinition;

// Frost Ogre: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROST_OGRE,
        "Frost Ogre",
        "{3}{R}{R}",
        &["Ogre", "Warrior"],
        5,
        3,
    )
}
