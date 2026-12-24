use crate::ids::CHILL_TO_THE_BONE;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chill to the Bone: Destroy target nonsnow creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHILL_TO_THE_BONE, "Chill to the Bone", "{3}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_supertype(Supertype::Snow),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
