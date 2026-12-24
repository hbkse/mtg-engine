use crate::helpers::*;
use crate::ids::TROVE_OF_TEMPTATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Trove of Temptation: Each opponent must attack you or a planeswalker you control with at least one creature each combat if able.
// At the beginning of your end step, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TROVE_OF_TEMPTATION, "Trove of Temptation", "{3}{R}")
        .with_ability(Ability::Static(
            StaticAbility::must_attack_with_at_least_one(Who::Opponent, Who::You),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::create_tokens(token("xln", token_ids::TREASURE), 1),
            )
            .with_text("At the beginning of your end step, create a Treasure token."),
        )
}
