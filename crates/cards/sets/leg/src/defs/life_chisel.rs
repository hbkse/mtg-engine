use crate::helpers::*;
use crate::ids::LIFE_CHISEL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::turn::Step;

// Life Chisel: Sacrifice a creature: You gain life equal to the sacrificed creature's toughness. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIFE_CHISEL, "Life Chisel", "{4}").with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(creatures_you_control())],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::PermanentsPaidForCost,
                        what: Quantity::Toughness,
                    },
                },
            )
        })
        .with_text("Sacrifice a creature: You gain life equal to the sacrificed creature's toughness. Activate only during your upkeep."),
    )
}
