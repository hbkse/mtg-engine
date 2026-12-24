use crate::helpers::*;
use crate::ids::GERMINATE_RECRUITS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Germinate Recruits: Create X 2/2 colorless Wizard Soldier creature tokens named Cadet, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GERMINATE_RECRUITS, "Germinate Recruits", "{2}{W}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("fra", token_ids::CADET)),
            count: Amount::life_gained_this_turn(),
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    )
}
