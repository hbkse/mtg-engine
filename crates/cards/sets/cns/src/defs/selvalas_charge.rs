use crate::helpers::*;
use crate::ids::SELVALAS_CHARGE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Selvala's Charge: Parley — Each player reveals the top card of their library. For each nonland card revealed this way, you create a 3/3 green Elephant creature token. Then each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SELVALAS_CHARGE, "Selvala's Charge", "{4}{G}").spell(
        vec![],
        parley(|nonland| {
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("cns", token_ids::ELEPHANT_3_3_GREEN),
                nonland,
            )
        }),
    )
}
