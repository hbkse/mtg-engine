use crate::ids::IMPALE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Impale: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPALE, "Impale", "{2}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}
