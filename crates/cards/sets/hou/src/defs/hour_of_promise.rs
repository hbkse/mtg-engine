use crate::helpers::*;
use crate::ids::HOUR_OF_PROMISE;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hour of Promise: Search your library for up to two land cards, put them onto the battlefield tapped, then shuffle. Then if you control three or more Deserts, create two 2/2 black Zombie creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOUR_OF_PROMISE, "Hour of Promise", "{4}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Land),
                2,
                CardDestination::BattlefieldTapped,
            ),
            Effect::when(
                control_at_least(ObjectFilter::permanent().subtype("Desert").you_control(), 3),
                Effect::create_tokens(token("hou", token_ids::ZOMBIE_2_2_BLACK), 2),
            ),
        ]),
    )
}
