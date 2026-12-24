use crate::token_ids::WHALE;
use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// A 3/3 blue Fish creature token with "When this creature dies, create a
/// 6/6 blue Whale creature token with 'When this creature dies, create a
/// 9/9 blue Kraken creature token.'"
pub fn token() -> CardDefinition {
    let whale = crate::tokens::token(&WHALE).expect("the 6/6 Whale token");
    creature("Fish", &[Color::Blue], &["Fish"], 3, 3).with_ability(
        Ability::when_dies(Effect::create_tokens(whale, 1)).with_text(
            "When this creature dies, create a 6/6 blue Whale creature token with \"When this creature dies, create a 9/9 blue Kraken creature token.\"",
        ),
    )
}
