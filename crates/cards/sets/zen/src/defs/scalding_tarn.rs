use crate::ids::SCALDING_TARN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scalding Tarn: {T}, Pay 1 life, Sacrifice this land: Search your library for an Island or Mountain card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(SCALDING_TARN, "Scalding Tarn").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayLife(1), Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Island").subtype("Mountain"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{T}, Pay 1 life, Sacrifice this land: Search your library for an Island or Mountain card, put it onto the battlefield, then shuffle."),
    )
}
