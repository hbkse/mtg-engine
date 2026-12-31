use crate::helpers::*;
use crate::ids::DAILY_BUGLE_NEWSPAPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Daily Bugle Newspaper: {2}, {T}: Draw a card, then discard a card. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DAILY_BUGLE_NEWSPAPER, "Daily Bugle Newspaper", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                draw_then_discard(1, 1),
                Effect::create_tokens(token("msc", token_ids::TREASURE), 1),
            ]),
        )
        .with_text("{2}, {T}: Draw a card, then discard a card. Create a Treasure token."),
    )
}
