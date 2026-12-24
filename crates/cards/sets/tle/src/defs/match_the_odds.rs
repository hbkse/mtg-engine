use crate::helpers::*;
use crate::ids::MATCH_THE_ODDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Match the Odds: Create a 1/1 white Ally creature token. Put a +1/+1 counter on it for each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MATCH_THE_ODDS, "Match the Odds", "{2}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                create_ally(1).named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(opponents_creatures()),
                },
            ]),
        )
}
