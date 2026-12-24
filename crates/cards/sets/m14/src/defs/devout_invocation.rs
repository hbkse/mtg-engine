use crate::helpers::*;
use crate::ids::DEVOUT_INVOCATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Devout Invocation: Tap any number of untapped creatures you control. Create a 4/4 white Angel creature token with flying for each creature tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVOUT_INVOCATION, "Devout Invocation", "{6}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::TapAnyNumber {
                filter: creatures_you_control().tapped(false),
            }
            .named("tapped"),
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("m14", token_ids::ANGEL_4_4_WHITE_FLYING)),
                count: Amount::named("tapped"),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
