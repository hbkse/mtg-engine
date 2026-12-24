use crate::helpers::*;
use crate::ids::AUDIENCE_WITH_TROSTANI;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Audience with Trostani: Create a 0/1 green Plant creature token, then draw cards equal to the number of differently named creature tokens you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AUDIENCE_WITH_TROSTANI, "Audience with Trostani", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("mkm", token_ids::PLANT_0_1_GREEN), 1),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control().token(true)),
                    what: Aggregate::DistinctNames,
                },
            },
        ]),
    )
}
