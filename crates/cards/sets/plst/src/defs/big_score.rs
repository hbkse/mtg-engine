use crate::helpers::*;
use crate::ids::BIG_SCORE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Big Score: As an additional cost to cast this spell, discard a card.
// Draw two cards and create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(BIG_SCORE, "Big Score", "{3}{R}")
        // Rule 601.2b: an additional cost.
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::create_tokens(token("snc", token_ids::TREASURE), 2),
            ]),
        )
}
