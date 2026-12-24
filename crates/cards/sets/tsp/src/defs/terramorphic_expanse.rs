use crate::ids::TERRAMORPHIC_EXPANSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Terramorphic Expanse: {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(TERRAMORPHIC_EXPANSE, "Terramorphic Expanse").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::search_library(ObjectFilter::basic_land_card_in_library(), 1, CardDestination::BattlefieldTapped),
        )
        .with_text("{T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
