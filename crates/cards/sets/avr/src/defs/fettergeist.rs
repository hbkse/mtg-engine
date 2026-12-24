use crate::helpers::*;
use crate::ids::FETTERGEIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Fettergeist: Flying
// At the beginning of your upkeep, sacrifice this creature unless you pay {1} for each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FETTERGEIST, "Fettergeist", "{2}{U}", &["Spirit"], 3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::ManaAmount {
                        amount: count(creatures_you_control().other()),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {1} for each other creature you control."),
        )
}
