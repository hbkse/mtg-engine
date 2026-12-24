use crate::helpers::*;
use crate::ids::BARREN_GLORY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Barren Glory: At the beginning of your upkeep, if you control no permanents other than this enchantment and have no cards in hand, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BARREN_GLORY, "Barren Glory", "{4}{W}{W}").with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::All(vec![
                Condition::Not(Box::new(control_at_least(
                    ObjectFilter::permanent().you_control().other(),
                    1,
                ))),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_hand().you_own()),
                    n: 1,
                })),
            ]),
            vec![],
            Effect::win_the_game(),
        )
        .with_text("At the beginning of your upkeep, if you control no permanents other than this enchantment and have no cards in hand, you win the game."),
    )
}
