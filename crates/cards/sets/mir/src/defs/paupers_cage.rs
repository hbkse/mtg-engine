use crate::helpers::*;
use crate::ids::PAUPERS_CAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Paupers' Cage: At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand, this artifact deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PAUPERS_CAGE, "Paupers' Cage", "{3}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::ActivePlayer),
                ),
                n: 3,
            })),
            vec![],
            Effect::damage(2, DamageTo::Players(PlayerRef::ActivePlayer)),
        )
        .with_text("At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand, this artifact deals 2 damage to that player."),
    )
}
