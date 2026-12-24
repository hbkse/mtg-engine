use crate::helpers::*;
use crate::ids::HELIOD_GOD_OF_THE_SUN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Heliod, God of the Sun: Indestructible
// As long as your devotion to white is less than five, Heliod isn't a creature.
// Other creatures you control have vigilance.
// {2}{W}{W}: Create a 2/1 white Cleric enchantment creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELIOD_GOD_OF_THE_SUN,
        "Heliod, God of the Sun",
        "{3}{W}",
        &["God"],
        5,
        6,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::White], 5))
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Vigilance,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}{W}")],
            vec![],
            Effect::create_tokens(token("ths", token_ids::CLERIC_2_1_WHITE), 1),
        )
        .with_text("{2}{W}{W}: Create a 2/1 white Cleric enchantment creature token."),
    )
}
