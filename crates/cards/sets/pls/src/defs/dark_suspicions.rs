use crate::helpers::*;
use crate::ids::DARK_SUSPICIONS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Dark Suspicions: At the beginning of each opponent's upkeep, that player loses X life, where X is the number of cards in that player's hand minus the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DARK_SUSPICIONS, "Dark Suspicions", "{2}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            // Rule 107.1b: a negative X loses no life.
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Minus(
                    Box::new(count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                    )),
                    Box::new(count(ObjectFilter::card_in_hand().you_own())),
                ),
            },
        )
        .with_text("At the beginning of each opponent's upkeep, that player loses X life, where X is the number of cards in that player's hand minus the number of cards in your hand."),
    )
}
