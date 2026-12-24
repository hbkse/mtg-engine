use crate::ids::MARAUDING_MAKO;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Marauding Mako: Whenever you discard one or more cards, put that many +1/+1 counters on this creature.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARAUDING_MAKO, "Marauding Mako", "{R}", &["Shark", "Pirate"], 1, 1)
        .with_ability(
            // Rule 603.2c: one trigger for the cards discarded together.
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::discarded(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any)),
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
