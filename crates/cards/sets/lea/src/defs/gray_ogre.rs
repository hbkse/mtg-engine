use crate::ids::GRAY_OGRE;
use mtg_engine_core::card::CardDefinition;

// Gray Ogre: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAY_OGRE, "Gray Ogre", "{2}{R}", &["Ogre"], 2, 2)
}
