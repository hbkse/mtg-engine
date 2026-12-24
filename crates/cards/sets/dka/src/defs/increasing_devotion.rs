use crate::helpers::*;
use crate::ids::INCREASING_DEVOTION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Increasing Devotion: Create five 1/1 white Human creature tokens. If this spell was cast from a graveyard, create ten of those tokens instead.
// Flashback {7}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCREASING_DEVOTION, "Increasing Devotion", "{3}{W}{W}")
        .with_ability(Ability::flashback("{7}{W}{W}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::CastFromGraveyard,
                Effect::create_tokens(token("dka", token_ids::HUMAN_1_1_WHITE), 10),
                Effect::create_tokens(token("dka", token_ids::HUMAN_1_1_WHITE), 5),
            ),
        )
}
