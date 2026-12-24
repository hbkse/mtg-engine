use crate::helpers::*;
use crate::ids::RAIDERS_SPOILS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Raiders' Spoils: Creatures you control get +1/+0.
// Whenever a Warrior you control deals combat damage to a player, you may pay 1 life. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAIDERS_SPOILS, "Raiders' Spoils", "{3}{B}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 0))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::permanent().you_control().subtype("Warrior"),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(1),
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a Warrior you control deals combat damage to a player, you may pay 1 life. If you do, draw a card."),
        )
}
