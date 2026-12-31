use crate::helpers::*;
use crate::ids::COLLECTORS_VAULT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Collector's Vault: {2}, {T}: Draw a card, then discard a card. Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COLLECTORS_VAULT, "Collector's Vault", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                draw_then_discard(1, 1),
                Effect::create_tokens(token("woe", token_ids::TREASURE), 1),
            ]),
        )
        .with_text("{2}, {T}: Draw a card, then discard a card. Create a Treasure token."),
    )
}
