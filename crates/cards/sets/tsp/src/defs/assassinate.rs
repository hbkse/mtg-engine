use crate::ids::ASSASSINATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Assassinate: Destroy target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ASSASSINATE, "Assassinate", "{2}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::Destroy(Objects::Target(0)),
    )
}
