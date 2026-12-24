use crate::helpers::*;
use crate::ids::SCALDING_TONGS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Scalding Tongs: At the beginning of your upkeep, if you have three or fewer cards in hand, this artifact deals 1 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCALDING_TONGS, "Scalding Tongs", "{2}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().you_control()),
                n: 4,
            })),
            vec![opponent_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("At the beginning of your upkeep, if you have three or fewer cards in hand, this artifact deals 1 damage to target opponent or planeswalker."),
    )
}
