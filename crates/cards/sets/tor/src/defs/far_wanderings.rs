use crate::helpers::*;
use crate::ids::FAR_WANDERINGS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Far Wanderings: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
// Threshold — If there are seven or more cards in your graveyard, instead search your library for up to three basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FAR_WANDERINGS, "Far Wanderings", "{2}{G}").spell(
        vec![],
        Effect::if_else(
            threshold(),
            search_basic_lands(3, CardDestination::BattlefieldTapped),
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        ),
    )
}
