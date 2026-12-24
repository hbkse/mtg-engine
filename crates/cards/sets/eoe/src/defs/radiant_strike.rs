use crate::ids::RADIANT_STRIKE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Radiant Strike: Destroy target artifact or tapped creature. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RADIANT_STRIKE, "Radiant Strike", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with_type(Artifact),
            ObjectFilter::creature().tapped(true),
        ]))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
