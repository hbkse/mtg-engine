use crate::helpers::*;
use crate::ids::STALWART_SUCCESSOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;

// Stalwart Successor: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever one or more counters are put on a creature you control, if it's the first time counters have been put on that creature this turn, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALWART_SUCCESSOR,
        "Stalwart Successor",
        "{1}{B}{G}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        // Rules 603.2 / 700.1: the first counters event about that creature
        // this turn; two kinds put at once are its first and second events,
        // so it triggers once.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CountersPut)
                    .object(creatures_you_control())
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever one or more counters are put on a creature you control, if it's the first time counters have been put on that creature this turn, put a +1/+1 counter on that creature."),
    )
}
