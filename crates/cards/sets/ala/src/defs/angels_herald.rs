use crate::helpers::*;
use crate::ids::ANGELS_HERALD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Angel's Herald: {2}{W}, {T}, Sacrifice a green creature, a white creature, and a blue creature: Search your library for a card named Empyrial Archangel, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let sacrifice =
        |color: Color| Cost::SacrificeMatching(ObjectFilter::creature().color(color).you_control());
    CardDefinition::creature(
        ANGELS_HERALD,
        "Angel's Herald",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{W}"),
                Cost::Tap,
                sacrifice(Color::Green),
                sacrifice(Color::White),
                sacrifice(Color::Blue),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().named("Empyrial Archangel"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{2}{W}, {T}, Sacrifice a green creature, a white creature, and a blue creature: Search your library for a card named Empyrial Archangel, put it onto the battlefield, then shuffle."),
    )
}
