use crate::ids::BIOESSENCE_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bioessence Hydra: Trample
// This creature enters with a +1/+1 counter on it for each loyalty counter on planeswalkers you control.
// Whenever one or more loyalty counters are put on planeswalkers you control, put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    let planeswalkers = || {
        ObjectFilter::permanent()
            .with_type(CardType::Planeswalker)
            .you_control()
    };
    CardDefinition::creature(
        BIOESSENCE_HYDRA,
        "Bioessence Hydra",
        "{3}{G}{U}",
        &["Hydra", "Mutant"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    // Rules 614.1c / 122.6a.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            over: Objects::Matching(planeswalkers()),
            what: Aggregate::TotalCounters(CounterKind::Loyalty),
        },
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for counters put at the same time; "that
            // many" is the counters.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::CountersPut)
                    .object(planeswalkers())
                    .with(EventPredicate::Counter(CounterKind::Loyalty))
                    .by(Who::Any),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever one or more loyalty counters are put on planeswalkers you control, put that many +1/+1 counters on this creature."),
    )
}
