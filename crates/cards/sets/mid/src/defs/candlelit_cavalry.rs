use crate::helpers::*;
use crate::ids::CANDLELIT_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Candlelit Cavalry: Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, this creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    let coven = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::DistinctPowers,
        },
        n: 3,
    };
    CardDefinition::creature(CANDLELIT_CAVALRY, "Candlelit Cavalry", "{4}{G}", &["Human", "Knight"], 5, 5)
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                coven(),
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            )
            .with_text("Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, this creature gains trample until end of turn."),
        )
}
