use crate::ids::THE_MASTER_OF_LAKE_TOWN;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Master of Lake-town: Deathtouch
// Whenever a player loses life, that player mills that many cards. (Damage causes loss of life.)
// When The Master of Lake-town dies, draw a card for each graveyard with seven or more cards in it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_MASTER_OF_LAKE_TOWN,
        "The Master of Lake-town",
        "{1}{B}{B}",
        &["Human", "Advisor"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::loses_life(Who::Any),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever a player loses life, that player mills that many cards."),
    )
    // Rule 404.1: each player has their own graveyard.
    .with_ability(
        Ability::when_dies(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::CountPlayers {
                players: PlayerRef::EachPlayer,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::card_in_graveyard().controlled_by_that_player(),
                        ),
                        what: Aggregate::Count,
                    },
                    n: 7,
                }),
            },
        })
        .with_text("When The Master of Lake-town dies, draw a card for each graveyard with seven or more cards in it."),
    )
}
