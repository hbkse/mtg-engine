use crate::helpers::*;
use crate::ids::PEACH_GARDEN_OATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Peach Garden Oath: You gain 2 life for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PEACH_GARDEN_OATH, "Peach Garden Oath", "{W}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(Box::new(count(creatures_you_control())), 2),
        },
    )
}
