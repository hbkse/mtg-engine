use crate::helpers::*;
use crate::ids::VOLRATHS_GARDENS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Volrath's Gardens: {2}, Tap an untapped creature you control: You gain 2 life. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VOLRATHS_GARDENS, "Volrath's Gardens", "{1}{G}").with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}"), Cost::tap_matching(creatures_you_control(), 1)],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("{2}, Tap an untapped creature you control: You gain 2 life. Activate only as a sorcery."),
    )
}
