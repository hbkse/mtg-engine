use crate::helpers::*;
use crate::ids::PIRATES_PILLAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pirate's Pillage: As an additional cost to cast this spell, discard a card.
// Draw two cards and create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PIRATES_PILLAGE, "Pirate's Pillage", "{3}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::create_tokens(token("rix", token_ids::TREASURE), 2),
            ]),
        )
}
