use crate::helpers::*;
use crate::ids::SONG_OF_TOTENTANZ;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Song of Totentanz: Create X 1/1 black Rat creature tokens with "This token can't block." Creatures you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SONG_OF_TOTENTANZ, "Song of Totentanz", "{X}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                Amount::X,
            ),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
        ]),
    )
}
