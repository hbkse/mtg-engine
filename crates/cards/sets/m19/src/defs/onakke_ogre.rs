use crate::ids::ONAKKE_OGRE;
use mtg_engine_core::card::CardDefinition;

// Onakke Ogre: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONAKKE_OGRE,
        "Onakke Ogre",
        "{2}{R}",
        &["Ogre", "Warrior"],
        4,
        2,
    )
}
