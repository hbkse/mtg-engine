use crate::helpers::*;
use crate::ids::PLANAR_INCISION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Planar Incision: Exile target artifact or creature, then return it to the battlefield under its owner's control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLANAR_INCISION, "Planar Incision", "{1}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
            },
        ]),
    )
}
