use crate::ids::ARCANE_SUBTRACTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Arcane Subtraction: Target creature gets -4/-0 until end of turn.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARCANE_SUBTRACTION, "Arcane Subtraction", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -4, 0), Effect::learn()]),
    )
}
