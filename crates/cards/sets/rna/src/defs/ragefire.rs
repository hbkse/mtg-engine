use crate::ids::RAGEFIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ragefire: Ragefire deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAGEFIRE, "Ragefire", "{1}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(3, 0))
}
