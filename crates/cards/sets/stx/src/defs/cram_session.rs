use crate::ids::CRAM_SESSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cram Session: You gain 4 life.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRAM_SESSION, "Cram Session", "{1}{B/G}").spell(
        vec![],
        Effect::seq(vec![Effect::gain_life(4), Effect::learn()]),
    )
}
