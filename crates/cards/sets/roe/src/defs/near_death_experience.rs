use crate::ids::NEAR_DEATH_EXPERIENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Near-Death Experience: At the beginning of your upkeep, if you have exactly 1 life, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        NEAR_DEATH_EXPERIENCE,
        "Near-Death Experience",
        "{2}{W}{W}{W}",
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountEquals {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 1,
            },
            vec![],
            Effect::win_the_game(),
        )
        .with_text(
            "At the beginning of your upkeep, if you have exactly 1 life, you win the game.",
        ),
    )
}
