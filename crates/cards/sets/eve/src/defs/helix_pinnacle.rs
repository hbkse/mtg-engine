use crate::helpers::*;
use crate::ids::HELIX_PINNACLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};

// Helix Pinnacle: Shroud (This enchantment can't be the target of spells or abilities.)
// {X}: Put X tower counters on this enchantment.
// At the beginning of your upkeep, if there are 100 or more tower counters on this enchantment, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HELIX_PINNACLE, "Helix Pinnacle", "{G}")
        .with_keywords(&[Keyword::Shroud])
        .with_ability(
            Ability::activated(
                vec![mana("{X}")],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("tower"),
                    count: Amount::X,
                },
            )
            .with_text("{X}: Put X tower counters on this enchantment."),
        )
        .with_ability(
            // Rule 603.4: the intervening "if"; if it has left, its counters
            // as it last existed count (608.2h).
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("tower")),
                    },
                    n: 100,
                },
                vec![],
                Effect::win_the_game(),
            )
            .with_text("At the beginning of your upkeep, if there are 100 or more tower counters on this enchantment, you win the game."),
        )
}
