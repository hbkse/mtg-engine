use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red Goblin Wizard creature token with prowess.
pub fn token() -> CardDefinition {
    creature("Goblin Wizard", &[Color::Red], &["Goblin", "Wizard"], 1, 1)
        .with_ability(Ability::prowess())
}
