use crate::helpers::*;
use crate::ids::FRACTAL_SUMMONING;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Fractal Summoning: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FRACTAL_SUMMONING, "Fractal Summoning", "{X}{G/U}{G/U}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("stx", token_ids::FRACTAL), 1).named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::X,
                },
            ]),
        )
}
