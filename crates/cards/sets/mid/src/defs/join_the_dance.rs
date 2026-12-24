use crate::helpers::*;
use crate::ids::JOIN_THE_DANCE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Join the Dance: Create two 1/1 white Human creature tokens.
// Flashback {3}{G}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JOIN_THE_DANCE, "Join the Dance", "{G}{W}")
        .with_ability(Ability::flashback("{3}{G}{W}"))
        .spell(
            vec![],
            Effect::create_tokens(token("mid", token_ids::HUMAN_1_1_WHITE), 2),
        )
}
