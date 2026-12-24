use crate::helpers::*;
use crate::ids::FUNGAL_SPROUTING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Fungal Sprouting: Create X 1/1 green Saproling creature tokens, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FUNGAL_SPROUTING, "Fungal Sprouting", "{3}{G}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("m13", token_ids::SAPROLING)),
            count: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::GreatestPower,
            },
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    )
}
