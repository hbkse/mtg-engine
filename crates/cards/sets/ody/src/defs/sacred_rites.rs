use crate::helpers::*;
use crate::ids::SACRED_RITES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Sacred Rites: Discard any number of cards. Creatures you control get +0/+1 until end of turn for each card discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SACRED_RITES, "Sacred Rites", "{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: None,
            }
            .named("discarded"),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(0),
                toughness: Amount::named("discarded"),
            },
        ]),
    )
}
