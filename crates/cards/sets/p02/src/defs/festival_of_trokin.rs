use crate::helpers::*;
use crate::ids::FESTIVAL_OF_TROKIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Festival of Trokin: You gain 2 life for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FESTIVAL_OF_TROKIN, "Festival of Trokin", "{W}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(Box::new(count(creatures_you_control())), 2),
        },
    )
}
