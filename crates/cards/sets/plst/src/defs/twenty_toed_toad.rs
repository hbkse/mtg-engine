use crate::helpers::*;
use crate::ids::TWENTY_TOED_TOAD;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};

// Twenty-Toed Toad: Your maximum hand size is twenty.
// Whenever you attack with two or more creatures, put a +1/+1 counter on this creature and draw a card.
// Whenever this creature attacks, you win the game if there are twenty or more counters on it or you have twenty or more cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWENTY_TOED_TOAD,
        "Twenty-Toed Toad",
        "{3}{U}",
        &["Frog", "Wizard"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::MaximumHandSize(
        Amount::Fixed(20),
    )))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 2),
            vec![],
            Effect::seq(vec![plus_one(Objects::This, 1), Effect::draw(1)]),
        )
        .with_text("Whenever you attack with two or more creatures, put a +1/+1 counter on this creature and draw a card."),
    )
    .with_ability(
        // Not an intervening "if" (603.4): it always triggers, and only
        // the resolving ability counts.
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::when(
                Condition::Any(vec![
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::TotalCounters,
                        },
                        n: 20,
                    },
                    cards_in_hand_at_least(20),
                ]),
                Effect::win_the_game(),
            ),
        )
        .with_text("Whenever this creature attacks, you win the game if there are twenty or more counters on it or you have twenty or more cards in hand."),
    )
}
