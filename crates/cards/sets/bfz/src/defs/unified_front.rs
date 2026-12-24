use crate::helpers::*;
use crate::ids::UNIFIED_FRONT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Unified Front: Converge — Create a 1/1 white Kor Ally creature token for each color of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNIFIED_FRONT, "Unified Front", "{3}{W}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("bfz", token_ids::KOR_ALLY),
            colors_spent(),
        ),
    )
}
