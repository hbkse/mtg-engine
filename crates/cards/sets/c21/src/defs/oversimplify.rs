use crate::helpers::*;
use crate::ids::OVERSIMPLIFY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};
// Oversimplify: Exile all creatures. Each player creates a 0/0 green and blue Fractal creature token and puts a number of +1/+1 counters on it equal to the total power of creatures they controlled that were exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OVERSIMPLIFY, "Oversimplify", "{3}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::creature())),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    Effect::create_tokens_for(
                        PlayerRef::ThatPlayer,
                        token("stx", token_ids::FRACTAL),
                        Amount::Fixed(1),
                    )
                    .named("created"),
                    Effect::PutCounters {
                        on: Objects::named("created"),
                        counter: CounterKind::PlusOnePlusOne,
                        // Rule 608.2h: each as it last existed on the
                        // battlefield, its controller too.
                        count: Amount::Aggregate {
                            over: Objects::InEvents {
                                event: Box::new(
                                    EventFilter::new(EventKind::ZoneChange)
                                        .from(FilterZone::Battlefield)
                                        .to(FilterZone::Exile)
                                        .object(
                                            ObjectFilter::creature().controlled_by_that_player(),
                                        ),
                                ),
                                window: Window::ThisResolution,
                                role: EventRole::Object,
                            },
                            what: Aggregate::TotalPowerAsLastExisted,
                        },
                    },
                ])),
            },
        ]),
    )
}
