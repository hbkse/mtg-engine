use crate::helpers::*;
use crate::ids::OWLBEAR_SHEPHERD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};

// Owlbear Shepherd: At the beginning of your end step, if creatures you control have total power 8 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OWLBEAR_SHEPHERD, "Owlbear Shepherd", "{2}{G}", &["Goblin", "Druid"], 1, 4)
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::TotalPower,
                    },
                    n: 8,
                },
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of your end step, if creatures you control have total power 8 or greater, draw a card."),
        )
}
