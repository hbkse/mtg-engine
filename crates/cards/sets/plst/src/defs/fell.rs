use crate::ids::FELL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fell: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FELL, "Fell", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}
