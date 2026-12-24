use crate::helpers::*;
use crate::ids::REDUCE_TO_DREAMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Reduce to Dreams: Return all artifacts and enchantments to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REDUCE_TO_DREAMS, "Reduce to Dreams", "{3}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(artifact_or_enchantment())),
    )
}
