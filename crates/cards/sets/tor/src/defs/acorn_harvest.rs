use crate::helpers::*;
use crate::ids::ACORN_HARVEST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Acorn Harvest: Create two 1/1 green Squirrel creature tokens.
// Flashback—{1}{G}, Pay 3 life. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ACORN_HARVEST, "Acorn Harvest", "{3}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("pcy", token_ids::SQUIRREL), 2),
        )
        .with_ability(Ability::flashback("{1}{G}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::PayLife(3)))
}
