use crate::ids::OGRE_RESISTER;
use mtg_engine_core::card::CardDefinition;

// Ogre Resister:
pub fn card() -> CardDefinition {
    CardDefinition::creature(OGRE_RESISTER, "Ogre Resister", "{2}{R}{R}", &["Ogre"], 4, 3)
}
