use crate::helpers::*;
use crate::ids::DARING_DEMOLITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Daring Demolition: Destroy target creature or Vehicle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DARING_DEMOLITION, "Daring Demolition", "{2}{B}{B}").spell(
        vec![TargetSpec::object(creature_or_vehicle())],
        Effect::Destroy(Objects::Target(0)),
    )
}
