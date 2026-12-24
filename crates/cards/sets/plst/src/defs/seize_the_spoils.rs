use crate::helpers::*;
use crate::ids::SEIZE_THE_SPOILS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Seize the Spoils: As an additional cost to cast this spell, discard a card. Draw two cards and create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEIZE_THE_SPOILS, "Seize the Spoils", "{2}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::create_tokens(token("fdn", token_ids::TREASURE), 1),
            ]),
        )
}
