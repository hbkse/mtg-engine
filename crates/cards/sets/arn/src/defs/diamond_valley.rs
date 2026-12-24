use crate::helpers::*;
use crate::ids::DIAMOND_VALLEY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Diamond Valley: {T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::land(DIAMOND_VALLEY, "Diamond Valley").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control())],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::PermanentsPaidForCost,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("{T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness."),
    )
}
