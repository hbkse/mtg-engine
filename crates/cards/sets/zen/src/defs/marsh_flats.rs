use crate::ids::MARSH_FLATS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Marsh Flats: {T}, Pay 1 life, Sacrifice this land: Search your library for a Plains or Swamp card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(MARSH_FLATS, "Marsh Flats").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayLife(1), Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Plains").subtype("Swamp"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{T}, Pay 1 life, Sacrifice this land: Search your library for a Plains or Swamp card, put it onto the battlefield, then shuffle."),
    )
}
