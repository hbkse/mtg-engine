use crate::ids::CINDER_STORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Cinder Storm: Cinder Storm deals 7 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CINDER_STORM, "Cinder Storm", "{6}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(7, 0))
}
