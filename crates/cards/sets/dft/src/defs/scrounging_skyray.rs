use crate::ids::SCROUNGING_SKYRAY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Scrounging Skyray: Flying
// Whenever you discard one or more cards, put that many +1/+1 counters on this creature.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCROUNGING_SKYRAY,
        "Scrounging Skyray",
        "{1}{U}",
        &["Fish", "Pirate"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 603.2c: one trigger for the cards discarded together.
        Ability::triggered(
            // Naming the discarded card (any card) makes the group's cards
            // "them" and their number `EventAmount`; without an object
            // pattern the amount would be the first event's, 0.
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You).object(ObjectFilter::in_zone(FilterZone::Any)),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever you discard one or more cards, put that many +1/+1 counters on this creature."),
    )
    .with_ability(Ability::cycling("{2}"))
}
