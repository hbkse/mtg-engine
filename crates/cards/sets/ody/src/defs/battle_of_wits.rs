use crate::helpers::*;
use crate::ids::BATTLE_OF_WITS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Battle of Wits: At the beginning of your upkeep, if you have 200 or more cards in your library, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BATTLE_OF_WITS, "Battle of Wits", "{3}{U}{U}").with_ability(
        // Rule 603.4: an intervening "if" clause. Rule 104.2a: a player wins
        // when all their opponents have lost.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_library().you_control()),
                n: 200,
            },
            vec![],
            Effect::win_the_game(),
        )
        .with_text("At the beginning of your upkeep, if you have 200 or more cards in your library, you win the game."),
    )
}
