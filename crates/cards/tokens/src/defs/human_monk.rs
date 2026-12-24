use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaType};

/// A 1/1 green Human Monk creature token with "{T}: Add {G}."
pub fn token() -> CardDefinition {
    creature("Human Monk", &[Color::Green], &["Human", "Monk"], 1, 1)
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
