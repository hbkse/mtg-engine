use crate::ids::GALLOPING_LIZROG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Galloping Lizrog: Trample
// When this creature enters, you may remove any number of +1/+1 counters from among creatures you control. If you do, put twice that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALLOPING_LIZROG,
        "Galloping Lizrog",
        "{3}{G}{U}",
        &["Frog", "Lizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        // Rules 122.1 / 608.2d: "any number" includes none, the "may".
        Ability::when_enters(Effect::seq(vec![
            Effect::remove_counters_from_among(
                Objects::Matching(ObjectFilter::creature().you_control()),
                CounterKind::PlusOnePlusOne,
            ).named("counters"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("counters"),
                    n: 1,
                },
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Scaled(Box::new(Amount::named("counters")), 2),
                },
            ),
        ]))
        .with_text("When this creature enters, you may remove any number of +1/+1 counters from among creatures you control. If you do, put twice that many +1/+1 counters on this creature."),
    )
}
