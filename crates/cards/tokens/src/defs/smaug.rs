use crate::token_ids::TREASURE;
use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// Smaug, a legendary 6/6 red Dragon creature token with flying, haste, and
/// "When Smaug dies, create fourteen Treasure tokens."
pub fn token() -> CardDefinition {
    let treasure = crate::tokens::token(&TREASURE).expect("the Treasure token");
    creature("Smaug", &[Color::Red], &["Dragon"], 6, 6)
        .legendary()
        .with_keywords(&[Flying, Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::create_tokens(treasure, 14),
            )
            .with_text("When this creature dies, create fourteen Treasure tokens."),
        )
}
