use crate::ids::UNYARO_BEE_STING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Unyaro Bee Sting: Unyaro Bee Sting deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNYARO_BEE_STING, "Unyaro Bee Sting", "{3}{G}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
