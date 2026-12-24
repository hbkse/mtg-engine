use crate::helpers::*;
use crate::ids::VIBRANT_CITYSCAPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Vibrant Cityscape: {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(VIBRANT_CITYSCAPE, "Vibrant Cityscape").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("{T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
