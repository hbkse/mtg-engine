use crate::helpers::*;
use crate::ids::NATURAL_CONNECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Natural Connection: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURAL_CONNECTION, "Natural Connection", "{2}{G}").spell(
        vec![],
        search_basic_lands(1, CardDestination::BattlefieldTapped),
    )
}
