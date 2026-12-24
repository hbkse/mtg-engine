use crate::ids::ROWANS_STALWARTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rowan's Stalwarts: When this creature enters, you may search your library and/or graveyard for a card named Rowan, Fearless Sparkmage, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROWANS_STALWARTS,
        "Rowan's Stalwarts",
        "{4}{R}",
        &["Human", "Knight"],
        5,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            // Rules 608.2d, 701.23a: the library, the graveyard or both;
            // only a library searched is shuffled.
            effect: Box::new(Effect::search_and_or(
                vec![CardSource::Library, CardSource::Graveyard],
                |from| Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any).named("Rowan, Fearless Sparkmage"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )),
        })
        .with_text("When this creature enters, you may search your library and/or graveyard for a card named Rowan, Fearless Sparkmage, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
}
