use crate::helpers::*;
use crate::ids::MELDED_MOXITE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Melded Moxite: When this artifact enters, you may discard a card. If you do, draw two cards.
// {3}, Sacrifice this artifact: Create a tapped 2/2 colorless Robot artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MELDED_MOXITE, "Melded Moxite", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(2))),
                    otherwise: None,
                },
            )
            .with_text("When this artifact enters, you may discard a card. If you do, draw two cards."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::SacrificeThis],
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("eoe", token_ids::ROBOT_2_2_COLORLESS)),
                    count: 1.into(),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("{3}, Sacrifice this artifact: Create a tapped 2/2 colorless Robot artifact creature token."),
        )
}
