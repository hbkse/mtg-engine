use crate::helpers::*;
use crate::ids::SECURE_THE_WASTES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Secure the Wastes: Create X 1/1 white Warrior creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SECURE_THE_WASTES, "Secure the Wastes", "{X}{W}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("dtk", token_ids::WARRIOR_1_1_WHITE),
            Amount::X,
        ),
    )
}
