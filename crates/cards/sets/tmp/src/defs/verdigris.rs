use crate::ids::VERDIGRIS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Verdigris: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VERDIGRIS, "Verdigris", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
