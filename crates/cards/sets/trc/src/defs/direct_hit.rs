use crate::ids::DIRECT_HIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Direct Hit: Direct Hit deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIRECT_HIT, "Direct Hit", "{2}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
