use crate::ids::THE_GAFFER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::turn::Step;

// The Gaffer: At the beginning of each end step, if you gained 3 or more life this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_GAFFER, "The Gaffer", "{2}{W}", &["Halfling", "Peasant"], 2, 3)
        .legendary()
        .with_ability(
            // Rule 603.4: checked as it triggers and as it resolves.
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::AmountAtLeast {
                    amount: Amount::life_gained_this_turn(),
                    n: 3,
                },
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of each end step, if you gained 3 or more life this turn, draw a card."),
        )
}
