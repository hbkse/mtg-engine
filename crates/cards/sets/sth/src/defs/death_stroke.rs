use crate::ids::DEATH_STROKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Death Stroke: Destroy target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATH_STROKE, "Death Stroke", "{B}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::Destroy(Objects::Target(0)),
    )
}
