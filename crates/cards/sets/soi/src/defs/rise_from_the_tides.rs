use crate::helpers::*;
use crate::ids::RISE_FROM_THE_TIDES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Rise from the Tides: Create a tapped 2/2 black Zombie creature token for each instant and sorcery card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISE_FROM_THE_TIDES, "Rise from the Tides", "{5}{U}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("soi", token_ids::ZOMBIE_2_2_BLACK)),
            count: count(instant_or_sorcery_in_your_graveyard()),
            tapped: true,
            counters: vec![],
            attached_to: None,
        },
    )
}
