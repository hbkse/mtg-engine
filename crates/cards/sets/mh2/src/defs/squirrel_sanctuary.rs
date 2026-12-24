use crate::helpers::*;
use crate::ids::SQUIRREL_SANCTUARY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Squirrel Sanctuary: When this enchantment enters, create a 1/1 green Squirrel creature token.
// Whenever a nontoken creature you control dies, you may pay {1}. If you do, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SQUIRREL_SANCTUARY, "Squirrel Sanctuary", "{G}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("mh2", token_ids::SQUIRREL), 1))
                .with_text("When this enchantment enters, create a 1/1 green Squirrel creature token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().token(false)),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a nontoken creature you control dies, you may pay {1}. If you do, return this enchantment to its owner's hand."),
        )
}
