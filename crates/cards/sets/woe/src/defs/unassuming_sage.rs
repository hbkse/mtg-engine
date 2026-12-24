use crate::helpers::*;
use crate::ids::UNASSUMING_SAGE;
use crate::token_ids::SORCERER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Unassuming Sage: When this creature enters, you may pay {2}. If you do, create a Sorcerer Role token attached to it. (Enchanted creature gets +1/+1 and has "Whenever this creature attacks, scry 1.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNASSUMING_SAGE,
        "Unassuming Sage",
        "{1}{W}",
        &["Human", "Peasant", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(create_role(SORCERER, Objects::This))),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may pay {2}. If you do, create a Sorcerer Role token attached to it."),
    )
}
