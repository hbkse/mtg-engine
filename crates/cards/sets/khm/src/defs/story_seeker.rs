use crate::ids::STORY_SEEKER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Story Seeker: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORY_SEEKER,
        "Story Seeker",
        "{1}{W}",
        &["Dwarf", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
}
