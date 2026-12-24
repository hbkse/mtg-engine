use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Monk", &[Color::White], &["Monk"], 1, 1)
        .with_ability(Ability::prowess().with_text("Prowess"))
}
