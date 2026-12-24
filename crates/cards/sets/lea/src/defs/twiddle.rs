use crate::ids::TWIDDLE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Twiddle: You may tap or untap target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TWIDDLE, "Twiddle", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[Artifact, Creature, Land]),
        )],
        Effect::Optional {
            effect: Box::new(Effect::ChoiceOf(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::Untap(Objects::Target(0)),
            ])),
        },
    )
}
