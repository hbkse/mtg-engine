use crate::ids::EMBER_SHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ember Shot: Ember Shot deals 3 damage to any target.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EMBER_SHOT, "Ember Shot", "{6}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::draw(1)]),
    )
}
