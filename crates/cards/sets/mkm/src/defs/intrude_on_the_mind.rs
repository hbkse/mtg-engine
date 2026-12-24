use crate::helpers::token;
use crate::ids::INTRUDE_ON_THE_MIND;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, CardSource, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::FilterZone;

// Intrude on the Mind: Reveal the top five cards of your library and separate them into two piles. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard. Create a 0/0 colorless Thopter artifact creature token with flying, then put a +1/+1 counter on it for each card put into your graveyard this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTRUDE_ON_THE_MIND, "Intrude on the Mind", "{3}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::separate_piles(
                CardSource::TopOfLibrary(5),
                PlayerRef::EachOpponent,
                CardDestination::Hand,
                CardDestination::Graveyard,
            ),
            Effect::create_tokens(token("mkm", token_ids::THOPTER_0_0_COLORLESS), 1)
                .named("created"),
            Effect::PutCounters {
                on: Objects::named("created"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::CountEvents {
                    event: EventFilter::new(EventKind::ZoneChange).to(FilterZone::Graveyard),
                    window: Window::ThisResolution,
                },
            },
        ]),
    )
}
