use crate::helpers::damage_each_opponent;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Avatar", &[Color::Black, Color::Red], &["Avatar"], 3, 6)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::when_attacks(damage_each_opponent(3))
                .with_text("Whenever this creature attacks, it deals 3 damage to each opponent."),
        )
}
