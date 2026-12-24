use crate::ids::EYETWITCH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eyetwitch: Flying
// When this creature dies, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EYETWITCH, "Eyetwitch", "{B}", &["Eye", "Bat"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(Trigger::this_dies(), vec![], Effect::learn())
                .with_text("When this creature dies, learn."),
        )
}
