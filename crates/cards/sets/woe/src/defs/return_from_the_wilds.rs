use crate::helpers::*;
use crate::ids::RETURN_FROM_THE_WILDS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Return from the Wilds: Choose two —
// • Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// • Create a 1/1 white Human creature token.
// • Create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETURN_FROM_THE_WILDS, "Return from the Wilds", "{2}{G}").modal_choose(
        2,
        false,
        vec![
            (
                vec![],
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            ),
            (
                vec![],
                Effect::create_tokens(token("woe", token_ids::HUMAN_1_1_WHITE), 1),
            ),
            (
                vec![],
                Effect::create_tokens(token("woe", token_ids::FOOD), 1),
            ),
        ],
    )
}
