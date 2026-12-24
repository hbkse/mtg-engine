use crate::helpers::*;
use crate::ids::DISCIPLE_OF_GRISELBRAND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Disciple of Griselbrand: {1}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DISCIPLE_OF_GRISELBRAND, "Disciple of Griselbrand", "{1}{B}", &["Human", "Cleric"], 1, 1)
        .with_ability(Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("{1}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness."))
}
