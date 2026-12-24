use crate::ids::SPARK_JOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Spark Jolt: Spark Jolt deals 1 damage to any target. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPARK_JOLT, "Spark Jolt", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(1, 0), Effect::scry(1)]),
    )
}
