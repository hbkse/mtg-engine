use crate::ids::GO_FOR_THE_THROAT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Go for the Throat: Destroy target nonartifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GO_FOR_THE_THROAT, "Go for the Throat", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
