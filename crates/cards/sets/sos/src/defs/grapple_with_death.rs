use crate::ids::GRAPPLE_WITH_DEATH;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grapple with Death: Destroy target artifact or creature. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRAPPLE_WITH_DEATH, "Grapple with Death", "{1}{B}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Artifact, Creature]),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(1),
        ]),
    )
}
