use crate::token_ids::TREASURE;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// A 2/2 red Goblin Shaman creature token with "Whenever this creature
/// attacks, create a Treasure token."
pub fn token() -> CardDefinition {
    let treasure = crate::tokens::token(&TREASURE).expect("the Treasure token");
    creature("Goblin Shaman", &[Color::Red], &["Goblin", "Shaman"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::create_tokens(treasure, 1),
        )
        .with_text("Whenever this creature attacks, create a Treasure token."),
    )
}
