use crate::ids::GUT_SHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Gut Shot: ({R/P} can be paid with either {R} or 2 life.)
// Gut Shot deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GUT_SHOT, "Gut Shot", "{R/P}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}
