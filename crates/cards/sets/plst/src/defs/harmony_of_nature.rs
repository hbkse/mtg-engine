use crate::helpers::*;
use crate::ids::HARMONY_OF_NATURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Harmony of Nature: Tap any number of untapped creatures you control. You gain 4 life for each creature tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARMONY_OF_NATURE, "Harmony of Nature", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::TapAnyNumber {
                filter: creatures_you_control().tapped(false),
            }
            .named("tapped"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::named("tapped")), 4),
            },
        ]),
    )
}
