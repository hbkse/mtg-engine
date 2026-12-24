use crate::ids::NO_ADMITTANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// No Admittance: No Admittance deals 3 damage to any target. Empower Jace 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NO_ADMITTANCE, "No Admittance", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::empower_jace(1)]),
    )
}
