use crate::ids::HAPPILY_EVER_AFTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Happily Ever After: When this enchantment enters, each player gains 5 life and draws a card.
// At the beginning of your upkeep, if there are five colors among permanents you control, there are six or more card types among permanents you control and/or cards in your graveyard, and your life total is greater than or equal to your starting life total, you win the game.
pub fn card() -> CardDefinition {
    let five_colors = Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::permanent().you_control()),
            what: Aggregate::DistinctColors,
        },
        n: 5,
    };
    // Rule 205.2a: card types among permanents you control and/or cards in
    // your graveyard.
    let six_types = Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::permanent().you_control(),
                ObjectFilter::card_in_graveyard().you_control(),
            ])),
            what: Aggregate::DistinctCardTypes,
        },
        n: 6,
    };
    let life_at_least_starting = Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::LifeOf(PlayerRef::Controller)),
            Box::new(Amount::StartingLife),
        ),
        n: 0,
    };
    CardDefinition::enchantment(HAPPILY_EVER_AFTER, "Happily Ever After", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::EachPlayer,
                    amount: Amount::Fixed(5),
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
            ]))
            .with_text("When this enchantment enters, each player gains 5 life and draws a card."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if"; rule 104.2b: you win the game
            // as each opponent loses it.
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::You),
                Condition::All(vec![five_colors, six_types, life_at_least_starting]),
                vec![],
                Effect::win_the_game(),
            )
            .with_text("At the beginning of your upkeep, if there are five colors among permanents you control, there are six or more card types among permanents you control and/or cards in your graveyard, and your life total is greater than or equal to your starting life total, you win the game."),
        )
}
