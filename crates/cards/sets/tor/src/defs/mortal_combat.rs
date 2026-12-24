use crate::helpers::*;
use crate::ids::MORTAL_COMBAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Mortal Combat: At the beginning of your upkeep, if twenty or more creature cards are in your graveyard, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MORTAL_COMBAT, "Mortal Combat", "{2}{B}{B}").with_ability(
        // Rule 603.4: an intervening "if" clause. Rule 104.2a: a player wins
        // when all their opponents have lost.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 20,
            },
            vec![],
            Effect::win_the_game(),
        )
        .with_text("At the beginning of your upkeep, if twenty or more creature cards are in your graveyard, you win the game."),
    )
}
