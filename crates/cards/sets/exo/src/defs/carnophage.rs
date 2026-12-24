use crate::helpers::*;
use crate::ids::CARNOPHAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Carnophage: At the beginning of your upkeep, tap this creature unless you pay 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARNOPHAGE, "Carnophage", "{B}", &["Zombie"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: Amount::Fixed(1),
                },
                then: None,
                otherwise: Some(Box::new(Effect::Tap(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, tap this creature unless you pay 1 life."),
    )
}
