use crate::ids::FLARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Flare: Flare deals 1 damage to any target.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLARE, "Flare", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(1, 0),
            // Rule 603.7a: a delayed triggered ability.
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        ]),
    )
}
