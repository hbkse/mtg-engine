use crate::ids::MAGMA_JET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Magma Jet: Magma Jet deals 2 damage to any target. Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGMA_JET, "Magma Jet", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(2, 0), Effect::scry(2)]),
    )
}
