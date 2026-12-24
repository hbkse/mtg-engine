use crate::helpers::*;
use crate::ids::SPORE_BURST;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Spore Burst: Domain — Create a 1/1 green Saproling creature token for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPORE_BURST, "Spore Burst", "{3}{G}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("con", token_ids::SAPROLING),
            domain(),
        ),
    )
}
