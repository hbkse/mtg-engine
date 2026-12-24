use crate::ids::EVISCERATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Eviscerate: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EVISCERATE, "Eviscerate", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}
