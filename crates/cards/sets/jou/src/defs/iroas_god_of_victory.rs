use crate::helpers::*;
use crate::ids::IROAS_GOD_OF_VICTORY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

// Iroas, God of Victory: Indestructible
// As long as your devotion to red and white is less than seven, Iroas isn't a creature.
// Creatures you control have menace.
// Prevent all damage that would be dealt to attacking creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IROAS_GOD_OF_VICTORY,
        "Iroas, God of Victory",
        "{2}{R}{W}",
        &["God"],
        7,
        4,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Red, Color::White], 7))
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Menace))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(creatures_you_control().attacking()),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
}
