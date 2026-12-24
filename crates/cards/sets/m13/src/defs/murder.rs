use crate::ids::MURDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Murder: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MURDER, "Murder", "{1}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}
