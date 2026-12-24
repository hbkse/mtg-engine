use crate::helpers::*;
use crate::ids::ENGINEERED_MIGHT;
use mtg_engine_core::ability::Keyword::{Trample, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Engineered Might: Choose one —
// • Target creature gets +5/+5 and gains trample until end of turn.
// • Creatures you control get +2/+2 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENGINEERED_MIGHT, "Engineered Might", "{3}{G}{W}").modal(vec![
        (
            vec![TargetSpec::creature()],
            pump_and_grant(0, 5, 5, Trample),
        ),
        (
            vec![],
            // Rule 611.2c: the creatures as it resolves.
            Effect::seq(vec![
                pump_team(2, 2),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
            ]),
        ),
    ])
}
