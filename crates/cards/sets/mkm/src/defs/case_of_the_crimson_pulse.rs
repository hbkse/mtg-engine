use crate::helpers::*;
use crate::ids::CASE_OF_THE_CRIMSON_PULSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Case of the Crimson Pulse: When this Case enters, discard a card, then draw two cards.
// To solve — You have no cards in hand. (If unsolved, solve at the beginning of your end step.)
// Solved — At the beginning of your upkeep, discard your hand, then draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::case(
        CASE_OF_THE_CRIMSON_PULSE,
        "Case of the Crimson Pulse",
        "{2}{R}",
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![discard(1), Effect::draw(2)]))
            .with_text("When this Case enters, discard a card, then draw two cards."),
    )
    .to_solve(
        "You have no cards in hand.",
        Condition::AmountEquals {
            amount: count(ObjectFilter::card_in_hand().you_own()),
            n: 0,
        },
    )
    .solved(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::draw(2),
            ]),
        )
        .with_text("At the beginning of your upkeep, discard your hand, then draw two cards."),
    )
}
