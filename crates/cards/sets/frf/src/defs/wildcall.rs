use crate::ids::WILDCALL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Wildcall: Manifest the top card of your library, then put X +1/+1 counters on it. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILDCALL, "Wildcall", "{X}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::manifest_top(1).named("manifested"),
            Effect::PutCounters {
                on: Objects::named("manifested"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
            },
        ]),
    )
}
