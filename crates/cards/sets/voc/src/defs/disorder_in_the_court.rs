use crate::helpers::*;
use crate::ids::DISORDER_IN_THE_COURT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Disorder in the Court: Exile X target creatures, then investigate X times. Return the exiled cards to the battlefield tapped under their owners' control at the beginning of the next end step. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISORDER_IN_THE_COURT, "Disorder in the Court", "{X}{W}{U}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            Effect::investigate_by(PlayerRef::Controller, Amount::X),
            at_next_end_step(Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            }),
        ]),
    )
}
