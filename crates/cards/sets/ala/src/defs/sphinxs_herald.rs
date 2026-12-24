use crate::helpers::*;
use crate::ids::SPHINXS_HERALD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sphinx's Herald: {2}{U}, {T}, Sacrifice a white creature, a blue creature, and a black creature: Search your library for a card named Sphinx Sovereign, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let sacrifice =
        |color: Color| Cost::SacrificeMatching(ObjectFilter::creature().color(color).you_control());
    CardDefinition::creature(
        SPHINXS_HERALD,
        "Sphinx's Herald",
        "{U}",
        &["Vedalken", "Wizard"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{U}"),
                Cost::Tap,
                sacrifice(Color::White),
                sacrifice(Color::Blue),
                sacrifice(Color::Black),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().named("Sphinx Sovereign"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{2}{U}, {T}, Sacrifice a white creature, a blue creature, and a black creature: Search your library for a card named Sphinx Sovereign, put it onto the battlefield, then shuffle."),
    )
}
