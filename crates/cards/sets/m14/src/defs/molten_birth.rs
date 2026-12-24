use crate::helpers::*;
use crate::ids::MOLTEN_BIRTH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Molten Birth: Create two 1/1 red Elemental creature tokens, then flip a coin. If you win the flip, return Molten Birth to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOLTEN_BIRTH, "Molten Birth", "{1}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("m14", token_ids::ELEMENTAL_1_1_RED), 2),
            // Rule 608.2n: the resolving spell returns to its owner's hand.
            Effect::flip_coin(Some(Effect::ReturnToHand(Objects::This)), None),
        ]),
    )
}
