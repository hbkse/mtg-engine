use crate::helpers::*;
use crate::ids::IMPERIAL_OATH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Imperial Oath: Create three 2/2 white Samurai creature tokens with vigilance. Scry 3.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPERIAL_OATH, "Imperial Oath", "{5}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("neo", token_ids::SAMURAI_2_2_WHITE_VIGILANCE), 3),
            Effect::scry(3),
        ]),
    )
}
