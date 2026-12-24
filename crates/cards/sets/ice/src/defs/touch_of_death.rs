use crate::ids::TOUCH_OF_DEATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Touch of Death: Touch of Death deals 1 damage to target player or planeswalker. You gain 1 life.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOUCH_OF_DEATH, "Touch of Death", "{2}{B}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            Effect::damage(1, 0),
            Effect::gain_life(1),
            // Rule 603.7a: a delayed triggered ability.
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        ]),
    )
}
