use crate::helpers::*;
use crate::ids::SUDDEN_DISAPPEARANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sudden Disappearance: Exile all nonland permanents target player controls. Return the exiled cards to the battlefield under their owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUDDEN_DISAPPEARANCE, "Sudden Disappearance", "{5}{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                nonland_permanent().controlled_by_target_or_its_controller(0),
            ))
            .named("exiled"),
            at_next_end_step(Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }),
        ]),
    )
}
