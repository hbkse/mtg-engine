use crate::helpers::*;
use crate::ids::HIDE_ON_THE_CEILING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hide on the Ceiling: Exile X target artifacts and/or creatures. Return the exiled cards to the battlefield under their owners' control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HIDE_ON_THE_CEILING, "Hide on the Ceiling", "{X}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature()).exactly(Amount::X)],
        Effect::seq(vec![
            // "The exiled cards" are the ones this spell exiled (rule
            // 607.2a), still in exile when the delayed trigger resolves.
            Effect::ExileWithSource(Objects::EachTarget),
            at_next_end_step(Effect::PutOntoBattlefield {
                what: Objects::ExiledWithThis,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }),
        ]),
    )
}
