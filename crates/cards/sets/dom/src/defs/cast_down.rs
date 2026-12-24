use crate::ids::CAST_DOWN;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cast Down: Destroy target nonlegendary creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAST_DOWN, "Cast Down", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_supertype(Supertype::Legendary),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
