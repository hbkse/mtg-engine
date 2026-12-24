use crate::ids::LONG_TERM_PLANS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Long-Term Plans: Search your library for a card, then shuffle and put that card third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LONG_TERM_PLANS, "Long-Term Plans", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            }
            .named("found"),
            Effect::PutIntoLibrary {
                what: Objects::named("found"),
                position: LibraryPosition::NthFromTop(3),
            },
        ]),
    )
}
