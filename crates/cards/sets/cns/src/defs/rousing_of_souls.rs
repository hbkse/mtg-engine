use crate::helpers::*;
use crate::ids::ROUSING_OF_SOULS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Rousing of Souls: Parley — Each player reveals the top card of their library. For each nonland card revealed this way, you create a 1/1 white Spirit creature token with flying. Then each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROUSING_OF_SOULS, "Rousing of Souls", "{2}{W}").spell(
        vec![],
        parley(|nonland| {
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("cns", token_ids::SPIRIT_1_1_WHITE_FLYING),
                nonland,
            )
        }),
    )
}
