use crate::ids::REKNIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reknit: Regenerate target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REKNIT, "Reknit", "{1}{G/W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::regenerate(Objects::Target(0)),
    )
}
