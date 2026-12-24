use crate::helpers::*;
use crate::ids::LILIANAS_CONTRACT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Liliana's Contract: When this enchantment enters, you draw four cards and you lose 4 life.
// At the beginning of your upkeep, if you control four or more Demons with different names, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LILIANAS_CONTRACT, "Liliana's Contract", "{3}{B}{B}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(4),
                lose(4, PlayerRef::Controller),
            ]))
            .with_text("When this enchantment enters, you draw four cards and you lose 4 life."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if"; 104.2a: in a two-player game
            // a player wins when their opponent loses.
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent().subtype("Demon").you_control(),
                        ),
                        what: Aggregate::DistinctNames,
                    },
                    n: 4,
                },
                vec![],
                Effect::win_the_game(),
            )
            .with_text("At the beginning of your upkeep, if you control four or more Demons with different names, you win the game."),
        )
}
