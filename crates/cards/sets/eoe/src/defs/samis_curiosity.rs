use crate::helpers::*;
use crate::ids::SAMIS_CURIOSITY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sami's Curiosity: You gain 2 life. Create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAMIS_CURIOSITY, "Sami's Curiosity", "{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_life(2),
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
        ]),
    )
}
