use crate::ids::MISTY_RAINFOREST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Misty Rainforest: {T}, Pay 1 life, Sacrifice this land: Search your library for a Forest or Island card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(MISTY_RAINFOREST, "Misty Rainforest").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayLife(1), Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Forest").subtype("Island"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{T}, Pay 1 life, Sacrifice this land: Search your library for a Forest or Island card, put it onto the battlefield, then shuffle."),
    )
}
