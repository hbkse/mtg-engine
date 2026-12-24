use crate::helpers::*;
use crate::ids::DISCERNING_FINANCIER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Discerning Financier: At the beginning of your upkeep, if an opponent controls more lands than you, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// {2}{W}: Choose another player. That player gains control of target Treasure you control. You draw a card.
pub fn card() -> CardDefinition {
    let lands = ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        DISCERNING_FINANCIER,
        "Discerning Financier",
        "{2}{W}",
        &["Human", "Noble"],
        2,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_upkeep(),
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
            Effect::create_tokens(token("woe", token_ids::TREASURE), 1),
        )
        .with_text("At the beginning of your upkeep, if an opponent controls more lands than you, create a Treasure token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Treasure").you_control(),
            )],
            // Two players: the other player is the opponent.
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::EachOpponent,
                    until_end_of_turn: false,
                },
                Effect::draw(1),
            ]),
        )
        .with_text("{2}{W}: Choose another player. That player gains control of target Treasure you control. You draw a card."),
    )
}
