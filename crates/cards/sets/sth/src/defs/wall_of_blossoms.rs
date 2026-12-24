use crate::ids::WALL_OF_BLOSSOMS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wall of Blossoms: Defender
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_BLOSSOMS,
        "Wall of Blossoms",
        "{1}{G}",
        &["Plant", "Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("When this creature enters, draw a card."),
    )
}
