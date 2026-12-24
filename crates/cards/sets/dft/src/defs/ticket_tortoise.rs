use crate::helpers::*;
use crate::ids::TICKET_TORTOISE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ticket Tortoise: Defender
// When this creature enters, if an opponent controls more lands than you, you create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    let lands = ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(TICKET_TORTOISE, "Ticket Tortoise", "{2}", &["Turtle"], 3, 1)
        .also_type(Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::ForAnyPlayer {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(count(lands.clone().controlled_by_that_player())),
                            Box::new(count(lands.you_control())),
                        ),
                        n: 1,
                    }),
                },
                vec![],
                Effect::create_tokens(token("dft", token_ids::TREASURE), 1),
            )
            .with_text("When this creature enters, if an opponent controls more lands than you, you create a Treasure token."),
        )
}
