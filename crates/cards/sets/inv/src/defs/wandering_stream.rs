use crate::helpers::*;
use crate::ids::WANDERING_STREAM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Wandering Stream: Domain — You gain 2 life for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WANDERING_STREAM, "Wandering Stream", "{2}{G}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(Box::new(domain()), 2),
        },
    )
}
