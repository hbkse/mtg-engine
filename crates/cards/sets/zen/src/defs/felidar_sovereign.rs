use crate::ids::FELIDAR_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Felidar Sovereign: Vigilance, lifelink
// At the beginning of your upkeep, if you have 40 or more life, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELIDAR_SOVEREIGN,
        "Felidar Sovereign",
        "{4}{W}{W}",
        &["Cat", "Beast"],
        4,
        6,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 40,
            },
            vec![],
            Effect::win_the_game(),
        )
        .with_text(
            "At the beginning of your upkeep, if you have 40 or more life, you win the game.",
        ),
    )
}
