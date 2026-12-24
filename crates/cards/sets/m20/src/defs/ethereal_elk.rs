use crate::ids::ETHEREAL_ELK;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ethereal Elk: Trample
// When this creature enters, you may search your library and/or graveyard for a card named Vivien, Nature's Avenger, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHEREAL_ELK,
        "Ethereal Elk",
        "{3}{G}{G}",
        &["Elk", "Spirit"],
        3,
        3,
    )
    .with_keywords(&[Trample])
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
                        .named("Vivien, Nature's Avenger"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )),
        })
        .with_text("When this creature enters, you may search your library and/or graveyard for a card named Vivien, Nature's Avenger, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
}
