use crate::helpers::*;
use crate::ids::YOU_COME_TO_A_RIVER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// You Come to a River: Choose one —
// • Fight the Current — Return target nonland permanent to its owner's hand.
// • Find a Crossing — Target creature gets +1/+0 until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YOU_COME_TO_A_RIVER, "You Come to a River", "{1}{U}").modal(vec![
        (
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ]),
        ),
    ])
}
