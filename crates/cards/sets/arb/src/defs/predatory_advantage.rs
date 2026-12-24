use crate::helpers::*;
use crate::ids::PREDATORY_ADVANTAGE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Predatory Advantage: At the beginning of each opponent's end step, if that player didn't cast a creature spell this turn, create a 2/2 green Lizard creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PREDATORY_ADVANTAGE, "Predatory Advantage", "{3}{R}{G}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Opponent),
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::cast(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature)),
                window: Window::ThisTurn,
            })),
            vec![],
            Effect::create_tokens(token("arb", token_ids::LIZARD_2_2_GREEN), 1),
        )
        .with_text("At the beginning of each opponent's end step, if that player didn't cast a creature spell this turn, create a 2/2 green Lizard creature token."),
    )
}
