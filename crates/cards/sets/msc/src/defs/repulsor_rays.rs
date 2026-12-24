use crate::ids::REPULSOR_RAYS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Repulsor Rays: Repulsor Rays deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REPULSOR_RAYS, "Repulsor Rays", "{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(3, 0))
}
