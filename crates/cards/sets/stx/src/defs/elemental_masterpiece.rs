use crate::helpers::*;
use crate::ids::ELEMENTAL_MASTERPIECE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elemental Masterpiece: Create two 4/4 blue and red Elemental creature tokens.
// {U/R}{U/R}, Discard this card: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELEMENTAL_MASTERPIECE, "Elemental Masterpiece", "{5}{U}{R}")
        .with_ability(
            Ability::activated(
                vec![mana("{U/R}{U/R}"), Cost::DiscardThis],
                vec![],
                Effect::create_tokens(token("stx", token_ids::TREASURE), 1),
            )
            .with_text("{U/R}{U/R}, Discard this card: Create a Treasure token."),
        )
        .spell(
            vec![],
            Effect::create_tokens(token("stx", token_ids::ELEMENTAL_4_4_BLUE_RED), 2),
        )
}
