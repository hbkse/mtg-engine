use crate::helpers::*;
use crate::ids::EMPTY_THE_WARRENS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Empty the Warrens: Create two 1/1 red Goblin creature tokens.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMPTY_THE_WARRENS, "Empty the Warrens", "{3}{R}")
        .spell(
            vec![],
            Effect::create_tokens(token("tsp", token_ids::GOBLIN_1_1_RED), 2),
        )
        .with_ability(Ability::storm())
}
