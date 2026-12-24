use crate::ids::TEFERIS_WAVECASTER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Teferi's Wavecaster: Flash
// When this creature enters, you may search your library and/or graveyard for a card named Teferi, Timeless Voyager, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEFERIS_WAVECASTER,
        "Teferi's Wavecaster",
        "{3}{U}{U}",
        &["Merfolk", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            // Rules 608.2d, 701.23a: the library, the graveyard or both;
            // only a library searched is shuffled.
            effect: Box::new(Effect::search_and_or(
                vec![CardSource::Library, CardSource::Graveyard],
                |from| Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .named("Teferi, Timeless Voyager"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )),
        })
        .with_text("When this creature enters, you may search your library and/or graveyard for a card named Teferi, Timeless Voyager, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
}
