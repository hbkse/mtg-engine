use crate::helpers::*;
use crate::ids::TRISKAIDEKAPHILE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Triskaidekaphile: You have no maximum hand size.
// At the beginning of your upkeep, if you have exactly thirteen cards in your hand, you win the game.
// {3}{U}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRISKAIDEKAPHILE, "Triskaidekaphile", "{1}{U}", &["Human", "Wizard"], 1, 3)
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountEquals {
                    amount: count(ObjectFilter::card_in_hand().you_own()),
                    n: 13,
                },
                vec![],
                Effect::win_the_game(),
            )
            .with_text("At the beginning of your upkeep, if you have exactly thirteen cards in your hand, you win the game."),
        )
        .with_ability(
            Ability::activated(vec![mana("{3}{U}")], vec![], Effect::draw(1))
                .with_text("{3}{U}: Draw a card."),
        )
}
