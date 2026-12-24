use crate::ids::FINAL_DEATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Final Death: Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FINAL_DEATH, "Final Death", "{4}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::exile(Objects::Target(0)),
    )
}
