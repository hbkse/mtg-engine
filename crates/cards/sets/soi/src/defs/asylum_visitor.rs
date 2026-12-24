use crate::helpers::*;
use crate::ids::ASYLUM_VISITOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Asylum Visitor: At the beginning of each player's upkeep, if that player has no cards in hand, you draw a card and you lose 1 life.
// Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASYLUM_VISITOR,
        "Asylum Visitor",
        "{1}{B}",
        &["Vampire", "Wizard"],
        3,
        1,
    )
    // Rule 603.4: an intervening "if" about the player whose upkeep it is.
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                ),
                n: 1,
            })),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("At the beginning of each player's upkeep, if that player has no cards in hand, you draw a card and you lose 1 life."),
    )
    .with_ability(Ability::madness("{1}{B}"))
}
