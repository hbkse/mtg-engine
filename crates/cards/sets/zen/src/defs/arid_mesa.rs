use crate::ids::ARID_MESA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Arid Mesa: {T}, Pay 1 life, Sacrifice this land: Search your library for a Mountain or Plains card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(ARID_MESA, "Arid Mesa").with_ability(Ability::activated(
        vec![Cost::Tap, Cost::PayLife(1), Cost::SacrificeThis],
        vec![],
        Effect::search_library(ObjectFilter::card_in_library() .subtype("Mountain") .subtype("Plains"), 1, CardDestination::Battlefield),
    ).with_text("{T}, Pay 1 life, Sacrifice this land: Search your library for a Mountain or Plains card, put it onto the battlefield, then shuffle."))
}
