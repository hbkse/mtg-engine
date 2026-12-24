use crate::ids::VALGAVOTHS_ONSLAUGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Valgavoth's Onslaught: Manifest dread X times, then put X +1/+1 counters on each of those creatures. (To manifest dread, look at the top two cards of your library, then put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VALGAVOTHS_ONSLAUGHT, "Valgavoth's Onslaught", "{X}{X}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::manifest_dread_times(Amount::X).named("manifested"),
            Effect::PutCounters {
                on: Objects::named("manifested"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
            },
        ]),
    )
}
