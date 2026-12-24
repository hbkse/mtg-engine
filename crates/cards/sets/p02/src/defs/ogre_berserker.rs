use crate::ids::OGRE_BERSERKER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Ogre Berserker: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_BERSERKER,
        "Ogre Berserker",
        "{4}{R}",
        &["Ogre", "Berserker"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Haste])
}
