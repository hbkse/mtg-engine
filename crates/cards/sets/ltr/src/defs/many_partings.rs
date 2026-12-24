use crate::helpers::*;
use crate::ids::MANY_PARTINGS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Many Partings: Search your library for a basic land card, reveal it, put it into your hand, then shuffle. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MANY_PARTINGS, "Many Partings", "{G}").spell(
        vec![],
        Effect::seq(vec![
            search_basic_lands(1, CardDestination::Hand),
            Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
        ]),
    )
}
