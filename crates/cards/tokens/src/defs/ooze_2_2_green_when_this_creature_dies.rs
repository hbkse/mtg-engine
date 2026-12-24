use crate::token_ids::OOZE_1_1_GREEN;
use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// A 2/2 green Ooze creature token with "When this creature dies, create
/// two 1/1 green Ooze creature tokens."
pub fn token() -> CardDefinition {
    let small = crate::tokens::token(&OOZE_1_1_GREEN).expect("the 1/1 Ooze token");
    creature("Ooze", &[Color::Green], &["Ooze"], 2, 2).with_ability(
        Ability::when_dies(Effect::create_tokens(small, 2))
            .with_text("When this creature dies, create two 1/1 green Ooze creature tokens."),
    )
}
