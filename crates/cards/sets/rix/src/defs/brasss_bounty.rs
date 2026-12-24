use crate::helpers::*;
use crate::ids::BRASSS_BOUNTY;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Brass's Bounty: For each land you control, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRASSS_BOUNTY, "Brass's Bounty", "{6}{R}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("fdn", token_ids::TREASURE)),
            count: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().with_type(Land).you_control()),
                what: Aggregate::Count,
            },
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    )
}
