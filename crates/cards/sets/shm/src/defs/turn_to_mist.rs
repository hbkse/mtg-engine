use crate::helpers::*;
use crate::ids::TURN_TO_MIST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Turn to Mist: Exile target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURN_TO_MIST, "Turn to Mist", "{1}{W/U}").spell(
        vec![TargetSpec::creature()],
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
