use crate::ids::DOMRIS_NODOROG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Domri's Nodorog: Trample
// When this creature enters, you may search your library and/or graveyard for a card named Domri, City Smasher, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOMRIS_NODOROG,
        "Domri's Nodorog",
        "{3}{R}{G}",
        &["Beast"],
        5,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_and_or(
                vec![CardSource::Library, CardSource::Graveyard],
                |from| Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any).named("Domri, City Smasher"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )),
        })
        .with_text("When this creature enters, you may search your library and/or graveyard for a card named Domri, City Smasher, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
}
