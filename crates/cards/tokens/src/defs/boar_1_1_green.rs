use crate::token_ids::FOOD;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// A 1/1 green Boar creature token with "When this creature dies, create a
/// Food token."
pub fn token() -> CardDefinition {
    let food = crate::tokens::token(&FOOD).expect("the Food token");
    creature("Boar", &[Color::Green], &["Boar"], 1, 1).with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::create_tokens(food, 1))
            .with_text("When this creature dies, create a Food token."),
    )
}
