use crate::helpers::*;
use crate::ids::HOLLOWBORN_BARGHEST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Hollowborn Barghest: At the beginning of your upkeep, if you have no cards in hand, each opponent loses 2 life.
// At the beginning of each opponent's upkeep, if that player has no cards in hand, they lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOWBORN_BARGHEST,
        "Hollowborn Barghest",
        "{5}{B}{B}",
        &["Demon", "Dog"],
        7,
        6,
    )
    // Rule 603.4: an intervening "if", checked on resolution too.
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().you_control()),
                n: 1,
            })),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("At the beginning of your upkeep, if you have no cards in hand, each opponent loses 2 life."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                ),
                n: 1,
            })),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("At the beginning of each opponent's upkeep, if that player has no cards in hand, they lose 2 life."),
    )
}
