use crate::ids::SOKENZAN_BRUISER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sokenzan Bruiser: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOKENZAN_BRUISER,
        "Sokenzan Bruiser",
        "{4}{R}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Mountainwalk])
}
