use crate::helpers::*;
use crate::ids::SHADOW_SUMMONING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Shadow Summoning: Create two tapped 1/1 white Spirit creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHADOW_SUMMONING, "Shadow Summoning", "{W}{B}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("ltr", token_ids::SPIRIT_1_1_WHITE_FLYING)),
            count: Amount::Fixed(2),
            tapped: true,
            counters: vec![],
            attached_to: None,
        },
    )
}
