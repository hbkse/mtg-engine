use crate::ids::IMMOLATING_GLARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Immolating Glare: Destroy target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IMMOLATING_GLARE, "Immolating Glare", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::Destroy(Objects::Target(0)),
    )
}
