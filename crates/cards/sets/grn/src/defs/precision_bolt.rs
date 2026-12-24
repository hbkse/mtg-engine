use crate::ids::PRECISION_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Precision Bolt: Precision Bolt deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRECISION_BOLT, "Precision Bolt", "{2}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
