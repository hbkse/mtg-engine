use crate::helpers::*;
use crate::ids::THEY_WENT_THIS_WAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// They Went This Way: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THEY_WENT_THIS_WAY, "They Went This Way", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            search_basic_lands(1, CardDestination::BattlefieldTapped),
            Effect::investigate(),
        ]),
    )
}
