use crate::helpers::*;
use crate::ids::ALLIANCE_OF_ARMS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Alliance of Arms: Join forces — Starting with you, each player may pay any amount of mana. Each player creates X 1/1 white Soldier creature tokens, where X is the total amount of mana paid this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALLIANCE_OF_ARMS, "Alliance of Arms", "{W}").spell(
        vec![],
        Effect::seq(vec![
            join_forces(),
            Effect::create_tokens_for(
                PlayerRef::EachPlayer,
                token("dmu", token_ids::SOLDIER_1_1_WHITE),
                Amount::named(JOIN_FORCES),
            ),
        ]),
    )
}
