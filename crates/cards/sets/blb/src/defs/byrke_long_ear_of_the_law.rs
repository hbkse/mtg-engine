use crate::helpers::*;
use crate::ids::BYRKE_LONG_EAR_OF_THE_LAW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Byrke, Long Ear of the Law: Vigilance
// When Byrke enters, put a +1/+1 counter on each of up to two target creatures.
// Whenever a creature you control with a +1/+1 counter on it attacks, double the number of +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BYRKE_LONG_EAR_OF_THE_LAW,
        "Byrke, Long Ear of the Law",
        "{4}{G}{W}",
        &["Rabbit", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature()).up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("When Byrke enters, put a +1/+1 counter on each of up to two target creatures."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(
                creatures_you_control().with(Predicate::Counter(CounterKind::PlusOnePlusOne)),
            ),
            vec![],
            Effect::DoubleCounters {
                on: Objects::Triggering,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it attacks, double the number of +1/+1 counters on it."),
    )
}
