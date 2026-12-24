use crate::helpers::*;
use crate::ids::BEHEMOTHS_HERALD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Behemoth's Herald: {2}{G}, {T}, Sacrifice a red creature, a green creature, and a white creature: Search your library for a card named Godsire, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let sacrifice =
        |color: Color| Cost::SacrificeMatching(ObjectFilter::creature().color(color).you_control());
    CardDefinition::creature(
        BEHEMOTHS_HERALD,
        "Behemoth's Herald",
        "{G}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{G}"),
                Cost::Tap,
                sacrifice(Color::Red),
                sacrifice(Color::Green),
                sacrifice(Color::White),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().named("Godsire"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{2}{G}, {T}, Sacrifice a red creature, a green creature, and a white creature: Search your library for a card named Godsire, put it onto the battlefield, then shuffle."),
    )
}
