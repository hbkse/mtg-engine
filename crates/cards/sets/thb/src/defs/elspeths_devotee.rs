use crate::ids::ELSPETHS_DEVOTEE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Elspeth's Devotee: When this creature enters, you may search your library and/or graveyard for a card named Elspeth, Undaunted Hero, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELSPETHS_DEVOTEE,
        "Elspeth's Devotee",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_and_or(
                vec![CardSource::Library, CardSource::Graveyard],
                |from| Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any).named("Elspeth, Undaunted Hero"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )),
        })
        .with_text("When this creature enters, you may search your library and/or graveyard for a card named Elspeth, Undaunted Hero, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
}
