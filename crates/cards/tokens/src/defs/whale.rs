use crate::token_ids::KRAKEN_9_9_BLUE;
use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// A 6/6 blue Whale creature token with "When this creature dies, create a
/// 9/9 blue Kraken creature token."
pub fn token() -> CardDefinition {
    let kraken = crate::tokens::token(&KRAKEN_9_9_BLUE).expect("the 9/9 Kraken token");
    creature("Whale", &[Color::Blue], &["Whale"], 6, 6).with_ability(
        Ability::when_dies(Effect::create_tokens(kraken, 1))
            .with_text("When this creature dies, create a 9/9 blue Kraken creature token."),
    )
}
