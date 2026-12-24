use crate::ids::FATEFUL_END;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fateful End: Fateful End deals 3 damage to any target. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATEFUL_END, "Fateful End", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::scry(1)]),
    )
}
