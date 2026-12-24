use crate::helpers::*;
use crate::ids::STORM_HERD;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Storm Herd: Create X 1/1 white Pegasus creature tokens with flying, where X is your life total.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STORM_HERD, "Storm Herd", "{8}{W}{W}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("c19", token_ids::PEGASUS_1_1_WHITE),
            Amount::LifeOf(PlayerRef::Controller),
        ),
    )
}
