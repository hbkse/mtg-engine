use crate::helpers::*;
use crate::ids::LEYLINE_INVOCATION;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Leyline Invocation: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LEYLINE_INVOCATION, "Leyline Invocation", "{5}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("stx", token_ids::FRACTAL), 1).named("created"),
            Effect::PutCounters {
                on: Objects::named("created"),
                counter: CounterKind::PlusOnePlusOne,
                count: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            },
        ]),
    )
}
