use crate::helpers::*;
use crate::ids::PROPER_BURIAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Proper Burial: Whenever a creature you control dies, you gain life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PROPER_BURIAL, "Proper Burial", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("Whenever a creature you control dies, you gain life equal to that creature's toughness."),
    )
}
