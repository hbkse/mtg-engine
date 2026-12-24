use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaType};

/// A 1/1 green Elf Druid creature token named Llanowar Elves with "{T}: Add
/// {G}."
pub fn token() -> CardDefinition {
    creature("Llanowar Elves", &[Color::Green], &["Elf", "Druid"], 1, 1)
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
