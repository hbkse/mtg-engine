use crate::ids::CALL_IN_A_PROFESSIONAL;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Call In a Professional: Players can't gain life this turn. Damage can't be prevented this turn. Call In a Professional deals 3 damage to any target. (Shield counters don't prevent this damage as they're removed.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CALL_IN_A_PROFESSIONAL, "Call In a Professional", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::this_turn_only(StaticAbility::cant_gain_life(Who::Any)),
            Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
            Effect::damage(3, 0),
        ]),
    )
}
