use crate::helpers::*;
use crate::ids::DARBA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Darba: At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARBA, "Darba", "{3}{G}", &["Bird", "Beast"], 5, 4).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}{G}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.",
        ),
    )
}
