use crate::helpers::*;
use crate::ids::QUARRELS_END;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Quarrel's End: As an additional cost to cast this spell, discard a card.
// Draw two cards and create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(QUARRELS_END, "Quarrel's End", "{2}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::create_tokens(token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
            ]),
        )
}
