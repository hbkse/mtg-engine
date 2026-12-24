use crate::helpers::*;
use crate::ids::MORBIUS_THE_LIVING_VAMPIRE;
use mtg_engine_core::ability::{Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Morbius the Living Vampire: Flying, vigilance, lifelink
// {U}{B}, Exile this card from your graveyard: Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORBIUS_THE_LIVING_VAMPIRE,
        "Morbius the Living Vampire",
        "{2}{U}{B}",
        &["Vampire", "Scientist", "Villain"],
        3,
        1,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance, Lifelink])
    .with_ability(graveyard_ability(
        vec![mana("{U}{B}"), Cost::ExileThis],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(2)),
                },
                position: LibraryPosition::BottomInAnyOrder,
            },
        ]),
        None,
        "{U}{B}, Exile this card from your graveyard: Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.",
    ))
}
