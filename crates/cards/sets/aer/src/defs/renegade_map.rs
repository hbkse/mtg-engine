use crate::ids::RENEGADE_MAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Renegade Map: This artifact enters tapped.
// {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RENEGADE_MAP, "Renegade Map", "{1}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("{T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
}
