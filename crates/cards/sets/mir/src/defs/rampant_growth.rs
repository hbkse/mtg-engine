use crate::helpers::*;
use crate::ids::RAMPANT_GROWTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Rampant Growth: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAMPANT_GROWTH, "Rampant Growth", "{1}{G}").spell(
        vec![],
        search_basic_lands(1, CardDestination::BattlefieldTapped),
    )
}
