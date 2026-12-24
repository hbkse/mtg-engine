use crate::ids::DOOMSDAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Doomsday: Search your library and graveyard for five cards and exile the rest. Put the chosen cards on top of your library in any order. You lose half your life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DOOMSDAY, "Doomsday", "{B}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 406.1: the cards not chosen are exiled (the library
            // isn't shuffled).
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![CardSource::Library, CardSource::Graveyard]),
                filter: ObjectFilter::in_zone(FilterZone::Any),
                min: 5,
                max: 5,
                destination: CardDestination::Stay,
                rest: RestDestination::Exile,
                together: vec![],
            }
            .named("taken"),
            // Rule 401.4: its owner orders them.
            Effect::PutIntoLibrary {
                what: Objects::named("taken"),
                position: LibraryPosition::TopInAnyOrder,
            },
            // Rule 107.1a: rounded up, as the card says.
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    round_up: true,
                },
            },
        ]),
    )
}
