use crate::ids::GNARLED_PROFESSOR;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gnarled Professor: Trample
// When this creature enters, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNARLED_PROFESSOR,
        "Gnarled Professor",
        "{2}{G}{G}",
        &["Treefolk", "Druid"],
        5,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::learn()).with_text("When this creature enters, learn."),
    )
}
