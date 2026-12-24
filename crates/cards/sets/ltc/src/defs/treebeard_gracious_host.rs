use crate::helpers::*;
use crate::ids::TREEBEARD_GRACIOUS_HOST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Treebeard, Gracious Host: Trample, ward {2}
// When Treebeard enters, create two Food tokens.
// Whenever you gain life, put that many +1/+1 counters on target Halfling or Treefolk.
pub fn card() -> CardDefinition {
    let typed = |t: &str| ObjectFilter::permanent().subtype(t);
    CardDefinition::creature(
        TREEBEARD_GRACIOUS_HOST,
        "Treebeard, Gracious Host",
        "{2}{G}{W}",
        &["Treefolk"],
        0,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("ltc", token_ids::FOOD), 2))
            .with_text("When Treebeard enters, create two Food tokens."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_of(vec![typed("Halfling"), typed("Treefolk")]),
            )],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever you gain life, put that many +1/+1 counters on target Halfling or Treefolk.",
        ),
    )
}
