use crate::ids::SHATTER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shatter: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHATTER, "Shatter", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
