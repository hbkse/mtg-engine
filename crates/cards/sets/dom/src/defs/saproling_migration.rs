use crate::helpers::*;
use crate::ids::SAPROLING_MIGRATION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Saproling Migration: Kicker {4} (You may pay an additional {4} as you cast this spell.)
// Create two 1/1 green Saproling creature tokens. If this spell was kicked, create four of those tokens instead.
pub fn card() -> CardDefinition {
    let saprolings = |n: u32| Effect::create_tokens(token("dom", token_ids::SAPROLING), n);
    CardDefinition::sorcery(SAPROLING_MIGRATION, "Saproling Migration", "{1}{G}")
        .with_ability(Ability::kicker("{4}"))
        .spell(
            vec![],
            Effect::if_else(Condition::Kicked, saprolings(4), saprolings(2)),
        )
}
