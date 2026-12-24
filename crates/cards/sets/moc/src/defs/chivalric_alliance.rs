use crate::helpers::*;
use crate::ids::CHIVALRIC_ALLIANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chivalric Alliance: Whenever you attack with two or more creatures, draw a card.
// {2}, Discard a card: Create a 2/2 white and blue Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CHIVALRIC_ALLIANCE, "Chivalric Alliance", "{1}{W}")
        .with_ability(
            Ability::triggered(Trigger::attack(Who::You, 2), vec![], Effect::draw(1))
                .with_text("Whenever you attack with two or more creatures, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::DiscardCard],
                vec![],
                Effect::create_tokens(token("mom", token_ids::KNIGHT_2_2_WHITE_BLUE), 1),
            )
            .with_text("{2}, Discard a card: Create a 2/2 white and blue Knight creature token with vigilance."),
        )
}
