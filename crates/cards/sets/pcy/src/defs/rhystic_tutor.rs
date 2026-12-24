use crate::helpers::*;
use crate::ids::RHYSTIC_TUTOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Rhystic Tutor: Unless any player pays {2}, search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RHYSTIC_TUTOR, "Rhystic Tutor", "{2}{B}").spell(
        vec![],
        unless_any_player_pays(
            cost("{2}"),
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        ),
    )
}
