use crate::helpers::*;
use crate::ids::MISERS_CAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Misers' Cage: At the beginning of each opponent's upkeep, if that player has five or more cards in hand, this artifact deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MISERS_CAGE, "Misers' Cage", "{3}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::ActivePlayer),
                ),
                n: 5,
            },
            vec![],
            Effect::damage(2, DamageTo::Players(PlayerRef::ActivePlayer)),
        )
        .with_text("At the beginning of each opponent's upkeep, if that player has five or more cards in hand, this artifact deals 2 damage to that player."),
    )
}
