use crate::helpers::*;
use crate::ids::TOUCH_OF_THE_ETERNAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Touch of the Eternal: At the beginning of your upkeep, count the number of permanents you control. Your life total becomes that number.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TOUCH_OF_THE_ETERNAL, "Touch of the Eternal", "{5}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rule 119.5: the player gains or loses the difference.
                Effect::SetLifeTotal {
                    player: PlayerRef::Controller,
                    amount: count(ObjectFilter::permanent().you_control()),
                },
            )
            .with_text("At the beginning of your upkeep, count the number of permanents you control. Your life total becomes that number."),
        )
}
