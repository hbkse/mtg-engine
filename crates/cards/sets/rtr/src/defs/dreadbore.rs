use crate::helpers::*;
use crate::ids::DREADBORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dreadbore: Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DREADBORE, "Dreadbore", "{B}{R}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::Destroy(Objects::Target(0)),
    )
}
