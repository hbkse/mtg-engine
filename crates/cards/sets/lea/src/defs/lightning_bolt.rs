use crate::ids::LIGHTNING_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lightning Bolt: Lightning Bolt deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTNING_BOLT, "Lightning Bolt", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
