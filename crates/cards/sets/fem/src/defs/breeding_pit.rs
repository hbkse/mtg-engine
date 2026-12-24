use crate::helpers::*;
use crate::ids::BREEDING_PIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Breeding Pit: At the beginning of your upkeep, sacrifice this enchantment unless you pay {B}{B}.
// At the beginning of your end step, create a 0/1 black Thrull creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BREEDING_PIT, "Breeding Pit", "{3}{B}")
        .with_ability(
            // Rule 118.12: "unless you pay".
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}{B}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this enchantment unless you pay {B}{B}.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::create_tokens(token("5ed", token_ids::THRULL_0_1_BLACK), 1),
            )
            .with_text("At the beginning of your end step, create a 0/1 black Thrull creature token."),
        )
}
