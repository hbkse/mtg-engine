use crate::helpers::*;
use crate::ids::EERIE_INTERLUDE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eerie Interlude: Exile any number of target creatures you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EERIE_INTERLUDE, "Eerie Interlude", "{2}{W}").spell(
        vec![TargetSpec::creature().you_control().any_number()],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // Rule 603.7c: the exiled cards, fixed now.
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
