use crate::ids::CONGREGATION_AT_DAWN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Congregation at Dawn: Search your library for up to three creature cards, reveal them, then shuffle and put those cards on top in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONGREGATION_AT_DAWN, "Congregation at Dawn", "{G}{G}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Creature),
                3,
                CardDestination::Stay,
            )
            .named("found"),
            Effect::PutIntoLibrary {
                what: Objects::named("found"),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]),
    )
}
