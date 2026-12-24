use crate::helpers::*;
use crate::ids::EPIC_STRUGGLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Epic Struggle: At the beginning of your upkeep, if you control twenty or more creatures, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EPIC_STRUGGLE, "Epic Struggle", "{2}{G}{G}")
    .with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::AmountAtLeast { amount: count(creatures_you_control()), n: 20 }, vec![], Effect::win_the_game()).with_text("At the beginning of your upkeep, if you control twenty or more creatures, you win the game."))
}
