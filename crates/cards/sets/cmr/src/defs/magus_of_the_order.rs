use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_ORDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Magus of the Order: {G}, {T}, Sacrifice this creature and another green creature: Search your library for a green creature card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_ORDER,
        "Magus of the Order",
        "{2}{G}{G}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{G}"),
                Cost::Tap,
                Cost::SacrificeThis,
                Cost::SacrificeMatching(creatures_you_control().color(Color::Green).other()),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .color(Color::Green),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{G}, {T}, Sacrifice this creature and another green creature: Search your library for a green creature card, put it onto the battlefield, then shuffle."),
    )
}
