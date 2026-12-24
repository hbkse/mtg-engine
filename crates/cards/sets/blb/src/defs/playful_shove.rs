use crate::ids::PLAYFUL_SHOVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Playful Shove: Playful Shove deals 1 damage to any target.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLAYFUL_SHOVE, "Playful Shove", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(1, 0), Effect::draw(1)]),
    )
}
