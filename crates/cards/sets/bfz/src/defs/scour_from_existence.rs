use crate::ids::SCOUR_FROM_EXISTENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scour from Existence: Exile target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCOUR_FROM_EXISTENCE, "Scour from Existence", "{7}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::exile(Objects::Target(0)),
    )
}
