use crate::ids::WARPATH_GHOUL;
use mtg_engine_core::card::CardDefinition;

// Warpath Ghoul: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARPATH_GHOUL, "Warpath Ghoul", "{2}{B}", &["Zombie"], 3, 2)
}
