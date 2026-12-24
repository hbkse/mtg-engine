use crate::helpers::*;
use crate::ids::CONQUERORS_PLEDGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Conqueror's Pledge: Kicker {6} (You may pay an additional {6} as you cast this spell.)
// Create six 1/1 white Kor Soldier creature tokens. If this spell was kicked, create twelve of those tokens instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONQUERORS_PLEDGE, "Conqueror's Pledge", "{2}{W}{W}{W}")
        .with_ability(Ability::kicker("{6}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::Kicked,
                Effect::create_tokens(token("zen", token_ids::KOR_SOLDIER), 12),
                Effect::create_tokens(token("zen", token_ids::KOR_SOLDIER), 6),
            ),
        )
}
