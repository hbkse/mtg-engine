use crate::ids::HORNET_STING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Hornet Sting: Hornet Sting deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HORNET_STING, "Hornet Sting", "{G}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}
