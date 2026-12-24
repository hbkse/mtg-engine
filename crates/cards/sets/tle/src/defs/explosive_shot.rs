use crate::ids::EXPLOSIVE_SHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Explosive Shot: Explosive Shot deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLOSIVE_SHOT, "Explosive Shot", "{1}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
