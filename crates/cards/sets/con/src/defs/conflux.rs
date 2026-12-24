use crate::ids::CONFLUX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Conflux: Search your library for a white card, a blue card, a black card, a red card, and a green card. Reveal those cards, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONFLUX, "Conflux", "{3}{W}{U}{B}{R}{G}").spell(
        vec![],
        Effect::search_library_for_each(
            [
                Color::White,
                Color::Blue,
                Color::Black,
                Color::Red,
                Color::Green,
            ]
            .into_iter()
            .map(|c| ObjectFilter::card_in_library().color(c))
            .collect(),
            CardDestination::Hand,
        ),
    )
}
