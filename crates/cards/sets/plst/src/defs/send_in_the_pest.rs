use crate::helpers::*;
use crate::ids::SEND_IN_THE_PEST;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Send in the Pest: Each opponent discards a card. You create a 1/1 black and green Pest creature token with "Whenever this token attacks, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEND_IN_THE_PEST, "Send in the Pest", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachOpponent,
                count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
            },
            Effect::create_tokens(
                token(
                    "sos",
                    token_ids::PEST_1_1_BLACK_GREEN_WHENEVER_THIS_TOKEN_ATTACKS,
                ),
                1,
            ),
        ]),
    )
}
