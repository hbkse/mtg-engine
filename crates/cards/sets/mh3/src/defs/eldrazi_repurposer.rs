use crate::helpers::*;
use crate::ids::ELDRAZI_REPURPOSER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eldrazi Repurposer: Devoid (This card has no color.)
// When you cast this spell and when this creature dies, create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDRAZI_REPURPOSER,
        "Eldrazi Repurposer",
        "{2}{G}",
        &["Eldrazi", "Drone"],
        3,
        3,
    )
    .devoid()
    .with_ability(
        // Rule 113.6k: the cast part works on the stack.
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::you_cast_this_spell(), Trigger::this_dies()]),
            vec![],
            Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
        )
        .with_text("When you cast this spell and when this creature dies, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\""),
    )
}
