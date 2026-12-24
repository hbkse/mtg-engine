use crate::helpers::cant_attack_or_block_alone;
use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 white Beast creature token with "This creature can't attack or
/// block alone."
pub fn token() -> CardDefinition {
    let (attack, block) = cant_attack_or_block_alone();
    creature("Beast", &[Color::White], &["Beast"], 4, 4)
        .with_ability(attack)
        .with_ability(block)
}
