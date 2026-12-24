use crate::ids::HAWKEATER_MOTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hawkeater Moth: Flying
// Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAWKEATER_MOTH,
        "Hawkeater Moth",
        "{3}{G}",
        &["Insect"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_keywords(&[Keyword::Shroud])
}
