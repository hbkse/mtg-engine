use crate::helpers::*;
use crate::ids::THUMBSCREWS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Thumbscrews: At the beginning of your upkeep, if you have five or more cards in hand, this artifact deals 1 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THUMBSCREWS, "Thumbscrews", "{2}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().you_control()),
                n: 5,
            },
            vec![opponent_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("At the beginning of your upkeep, if you have five or more cards in hand, this artifact deals 1 damage to target opponent or planeswalker."),
    )
}
