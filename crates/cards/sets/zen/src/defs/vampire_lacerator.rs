use crate::helpers::*;
use crate::ids::VAMPIRE_LACERATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Vampire Lacerator: At the beginning of your upkeep, you lose 1 life unless an opponent has 10 or less life.
pub fn card() -> CardDefinition {
    let opponent_low = Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        // Life of 10 or less: 11 minus life is at least 1.
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::Fixed(11)),
                Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            ),
            n: 1,
        }),
    };
    CardDefinition::creature(
        VAMPIRE_LACERATOR,
        "Vampire Lacerator",
        "{B}",
        &["Vampire", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::when(
                Condition::Not(Box::new(opponent_low)),
                lose(1, PlayerRef::Controller),
            ),
        )
        .with_text("At the beginning of your upkeep, you lose 1 life unless an opponent has 10 or less life."),
    )
}
