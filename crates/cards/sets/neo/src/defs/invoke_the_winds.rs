use crate::helpers::*;
use crate::ids::INVOKE_THE_WINDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Invoke the Winds: Gain control of target artifact or creature. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INVOKE_THE_WINDS, "Invoke the Winds", "{1}{U}{U}{U}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
