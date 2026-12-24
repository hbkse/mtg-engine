use crate::ids::FIERY_FINISH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fiery Finish: Fiery Finish deals 7 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIERY_FINISH, "Fiery Finish", "{4}{R}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(7, 0))
}
