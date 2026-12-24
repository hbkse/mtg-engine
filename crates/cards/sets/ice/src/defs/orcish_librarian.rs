use crate::helpers::*;
use crate::ids::ORCISH_LIBRARIAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Orcish Librarian: {R}, {T}: Look at the top eight cards of your library. Exile four of them at random, then put the rest on top of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCISH_LIBRARIAN,
        "Orcish Librarian",
        "{1}{R}",
        &["Orc"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                // Rule 608.2c: "the rest" are the cards looked at that are
                // still on top.
                Effect::call("remembered", Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(8)),
                }),
                Effect::LookAt {
                    what: Objects::named("remembered"),
                    player: PlayerRef::Controller,
                },
                Effect::ChooseAtRandom {
                    among: Objects::named("remembered"),
                    filter: ObjectFilter::card_in_library(),
                    count: 4,
                }.named("chosen"),
                Effect::exile(Objects::named("chosen")),
                Effect::PutIntoLibrary {
                    what: Objects::named("remembered"),
                    position: LibraryPosition::TopInAnyOrder,
                },
            ]),
        )
        .with_text("{R}, {T}: Look at the top eight cards of your library. Exile four of them at random, then put the rest on top of your library in any order."),
    )
}
