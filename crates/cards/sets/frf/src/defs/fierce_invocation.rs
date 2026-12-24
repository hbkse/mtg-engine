use crate::ids::FIERCE_INVOCATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Fierce Invocation: Manifest the top card of your library, then put two +1/+1 counters on it. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIERCE_INVOCATION, "Fierce Invocation", "{4}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::manifest_top(1).named("manifested"),
            Effect::PutCounters {
                on: Objects::named("manifested"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        ]),
    )
}
