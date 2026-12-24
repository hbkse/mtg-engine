use crate::helpers::*;
use crate::ids::TEEMING_DRAGONSTORM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Teeming Dragonstorm: When this enchantment enters, create two 2/2 white Soldier creature tokens.
// When a Dragon you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEEMING_DRAGONSTORM, "Teeming Dragonstorm", "{3}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("tdm", token_ids::SOLDIER_2_2_WHITE), 2),
            )
            .with_text(
                "When this enchantment enters, create two 2/2 white Soldier creature tokens.",
            ),
        )
        .with_ability(dragonstorm_return())
}
