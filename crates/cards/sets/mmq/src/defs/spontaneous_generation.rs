use crate::helpers::*;
use crate::ids::SPONTANEOUS_GENERATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Spontaneous Generation: Create a 1/1 green Saproling creature token for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPONTANEOUS_GENERATION, "Spontaneous Generation", "{3}{G}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("mmq", token_ids::SAPROLING)),
            count: count(ObjectFilter::card_in_hand().you_own()),
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    )
}
