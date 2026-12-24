use crate::helpers::*;
use crate::ids::AKKI_RONIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Akki Ronin: Whenever a Samurai or Warrior you control attacks alone, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKKI_RONIN, "Akki Ronin", "{1}{R}", &["Goblin", "Samurai"], 1, 3)
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(samurai_or_warrior_you_control()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a Samurai or Warrior you control attacks alone, you may discard a card. If you do, draw a card."),
        )
}
