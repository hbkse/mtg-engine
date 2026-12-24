use crate::ids::IGNEOUS_INSPIRATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Igneous Inspiration: Igneous Inspiration deals 3 damage to any target.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IGNEOUS_INSPIRATION, "Igneous Inspiration", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::learn()]),
    )
}
