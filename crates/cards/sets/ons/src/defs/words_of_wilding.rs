use crate::helpers::*;
use crate::ids::WORDS_OF_WILDING;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Words of Wilding: {1}: The next time you would draw a card this turn, create a 2/2 green Bear creature token instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WORDS_OF_WILDING, "Words of Wilding", "{2}{G}").with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            next_draw_becomes(Effect::create_tokens(
                token("ons", token_ids::BEAR_2_2_GREEN),
                1,
            )),
        )
        .with_text("{1}: The next time you would draw a card this turn, create a 2/2 green Bear creature token instead."),
    )
}
