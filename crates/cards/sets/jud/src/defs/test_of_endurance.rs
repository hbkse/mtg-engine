use crate::ids::TEST_OF_ENDURANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Test of Endurance: At the beginning of your upkeep, if you have 50 or more life, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEST_OF_ENDURANCE, "Test of Endurance", "{2}{W}{W}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 50,
            },
            vec![],
            Effect::win_the_game(),
        )
        .with_text(
            "At the beginning of your upkeep, if you have 50 or more life, you win the game.",
        ),
    )
}
