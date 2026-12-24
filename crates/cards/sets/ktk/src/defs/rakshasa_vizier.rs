use crate::ids::RAKSHASA_VIZIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
// Rakshasa Vizier: Whenever one or more cards are put into exile from your graveyard, put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAKSHASA_VIZIER, "Rakshasa Vizier", "{2}{B}{G}{U}", &["Demon"], 4, 4)
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .to(FilterZone::Exile)
                    .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
            ),
            vec![],
            Effect::PutCounters { on: Objects::This, counter: CounterKind::PlusOnePlusOne, count: Amount::EventAmount },
        )
        .with_text("Whenever one or more cards are put into exile from your graveyard, put that many +1/+1 counters on this creature."),
    )
}
