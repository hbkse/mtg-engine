use crate::ids::FINAL_REWARD;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Final Reward: Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FINAL_REWARD, "Final Reward", "{4}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::exile(Objects::Target(0)),
    )
}
