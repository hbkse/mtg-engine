use crate::helpers::*;
use crate::ids::GRIP_OF_PHYRESIS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grip of Phyresis: Gain control of target Equipment, then create a 0/0 black Phyrexian Germ creature token and attach that Equipment to it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRIP_OF_PHYRESIS, "Grip of Phyresis", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Equipment"),
        )],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::create_tokens(token("c16", token_ids::GERM), 1).named("created"),
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::named("created"),
            },
        ]),
    )
}
