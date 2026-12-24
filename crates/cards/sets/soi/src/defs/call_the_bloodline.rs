use crate::helpers::*;
use crate::ids::CALL_THE_BLOODLINE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Call the Bloodline: {1}, Discard a card: Create a 1/1 black Vampire Knight creature token with lifelink. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CALL_THE_BLOODLINE, "Call the Bloodline", "{1}{B}").with_ability(
        Ability::activated_once_per_turn(
            vec![mana("{1}"), Cost::DiscardCard],
            vec![],
            Effect::create_tokens(token("soi", token_ids::VAMPIRE_KNIGHT), 1),
        )
        .with_text("{1}, Discard a card: Create a 1/1 black Vampire Knight creature token with lifelink. Activate only once each turn."),
    )
}
