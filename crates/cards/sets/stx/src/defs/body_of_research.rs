use crate::helpers::*;
use crate::ids::BODY_OF_RESEARCH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Body of Research: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of cards in your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BODY_OF_RESEARCH, "Body of Research", "{G}{G}{G}{U}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("stx", token_ids::FRACTAL), 1).named("created"),
            Effect::PutCounters {
                on: Objects::named("created"),
                counter: CounterKind::PlusOnePlusOne,
                count: count(ObjectFilter::card_in_library().you_own()),
            },
        ]),
    )
}
