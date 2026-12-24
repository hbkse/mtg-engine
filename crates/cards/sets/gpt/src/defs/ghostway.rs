use crate::helpers::*;
use crate::ids::GHOSTWAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ghostway: Exile each creature you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GHOSTWAY, "Ghostway", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(creatures_you_control())).named("exiled"),
            // Rule 603.7c: the exiled cards, fixed now (tokens don't return).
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
