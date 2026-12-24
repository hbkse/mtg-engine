use crate::helpers::*;
use crate::ids::GIMBAL_GREMLIN_PRODIGY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Gimbal, Gremlin Prodigy: Artifact creatures you control have trample.
// At the beginning of your end step, create a 0/0 red Gremlin artifact creature token. Put X +1/+1 counters on it, where X is the number of differently named artifact tokens you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIMBAL_GREMLIN_PRODIGY,
        "Gimbal, Gremlin Prodigy",
        "{2}{G}{U}{R}",
        &["Gremlin", "Artificer"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(
        creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        Keyword::Trample,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("moc", token_ids::GREMLIN_0_0_RED), 1).named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .token(true)
                                .you_control(),
                        ),
                        what: Aggregate::DistinctNames,
                    },
                },
            ]),
        )
        .with_text("At the beginning of your end step, create a 0/0 red Gremlin artifact creature token. Put X +1/+1 counters on it, where X is the number of differently named artifact tokens you control."),
    )
}
