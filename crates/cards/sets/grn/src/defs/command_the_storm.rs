use crate::ids::COMMAND_THE_STORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Command the Storm: Command the Storm deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMMAND_THE_STORM, "Command the Storm", "{4}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
