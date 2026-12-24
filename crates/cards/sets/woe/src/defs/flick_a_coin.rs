use crate::helpers::*;
use crate::ids::FLICK_A_COIN;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flick a Coin: Flick a Coin deals 1 damage to any target. You create a Treasure token.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLICK_A_COIN, "Flick a Coin", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(1, 0),
            Effect::create_tokens(token("woe", token_ids::TREASURE), 1),
            Effect::draw(1),
        ]),
    )
}
