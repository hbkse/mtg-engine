use crate::helpers::*;
use crate::ids::CLOCKWORK_FOX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Clockwork Fox: When this creature leaves the battlefield, you draw two cards and each opponent draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOCKWORK_FOX, "Clockwork Fox", "{3}", &["Fox"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    Effect::DrawCards {
                        player: PlayerRef::EachOpponent,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("When this creature leaves the battlefield, you draw two cards and each opponent draws a card."),
        )
}
