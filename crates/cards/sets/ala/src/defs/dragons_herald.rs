use crate::helpers::*;
use crate::ids::DRAGONS_HERALD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Dragon's Herald: {2}{R}, {T}, Sacrifice a black creature, a red creature, and a green creature: Search your library for a card named Hellkite Overlord, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let sacrifice =
        |color: Color| Cost::SacrificeMatching(ObjectFilter::creature().color(color).you_control());
    CardDefinition::creature(
        DRAGONS_HERALD,
        "Dragon's Herald",
        "{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{R}"),
                Cost::Tap,
                sacrifice(Color::Black),
                sacrifice(Color::Red),
                sacrifice(Color::Green),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().named("Hellkite Overlord"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{2}{R}, {T}, Sacrifice a black creature, a red creature, and a green creature: Search your library for a card named Hellkite Overlord, put it onto the battlefield, then shuffle."),
    )
}
