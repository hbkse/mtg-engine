use crate::ids::CHILD_OF_NIGHT;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;

// Child of Night: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHILD_OF_NIGHT,
        "Child of Night",
        "{1}{B}",
        &["Vampire"],
        2,
        1,
    )
    .with_keywords(&[Lifelink])
}
