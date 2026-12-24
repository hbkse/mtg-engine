use crate::ids::BATHE_IN_DRAGONFIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bathe in Dragonfire: Bathe in Dragonfire deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BATHE_IN_DRAGONFIRE, "Bathe in Dragonfire", "{2}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
