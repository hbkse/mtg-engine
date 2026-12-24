use crate::ids::BLACK_SUNS_ZENITH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Black Sun's Zenith: Put X -1/-1 counters on each creature. Shuffle Black Sun's Zenith into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLACK_SUNS_ZENITH, "Black Sun's Zenith", "{X}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::creature()),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::X,
            },
            // Rule 608.2n: the resolving spell is shuffled into its owner's
            // library instead of going to the graveyard.
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
