use crate::ids::POP_QUIZ;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pop Quiz: Draw a card.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(POP_QUIZ, "Pop Quiz", "{2}{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(1), Effect::learn()]))
}
