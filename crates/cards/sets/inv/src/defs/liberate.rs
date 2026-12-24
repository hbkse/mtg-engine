use crate::helpers::*;
use crate::ids::LIBERATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Liberate: Exile target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIBERATE, "Liberate", "{1}{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // Rules 603.7c / 400.7j: the exiled card, fixed now; a token
            // ceases to exist and doesn't return.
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
