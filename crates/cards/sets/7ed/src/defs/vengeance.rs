use crate::ids::VENGEANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vengeance: Destroy target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VENGEANCE, "Vengeance", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::Destroy(Objects::Target(0)),
    )
}
