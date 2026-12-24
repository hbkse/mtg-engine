use crate::token_ids::DRAGON_2_2_RED;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword::Defender, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// "A 0/2 red Dragon Egg creature token with defender and 'When this token
/// dies, create a 2/2 red Dragon creature token with flying and "{R}: This
/// token gets +1/+0 until end of turn."'"
pub fn token() -> CardDefinition {
    let dragon = crate::tokens::token(&DRAGON_2_2_RED).expect("the Dragon token");
    creature("Dragon Egg", &[Color::Red], &["Dragon", "Egg"], 0, 2)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::create_tokens(dragon, 1),
            )
            .with_text("When this creature dies, create a 2/2 red Dragon creature token with flying and \"{R}: This creature gets +1/+0 until end of turn.\""),
        )
}
