use crate::helpers::*;
use crate::ids::DEMONS_HERALD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Demon's Herald: {2}{B}, {T}, Sacrifice a blue creature, a black creature, and a red creature: Search your library for a card named Prince of Thralls, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let sacrifice =
        |color: Color| Cost::SacrificeMatching(ObjectFilter::creature().color(color).you_control());
    CardDefinition::creature(
        DEMONS_HERALD,
        "Demon's Herald",
        "{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::Tap,
                sacrifice(Color::Blue),
                sacrifice(Color::Black),
                sacrifice(Color::Red),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().named("Prince of Thralls"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{2}{B}, {T}, Sacrifice a blue creature, a black creature, and a red creature: Search your library for a card named Prince of Thralls, put it onto the battlefield, then shuffle."),
    )
}
