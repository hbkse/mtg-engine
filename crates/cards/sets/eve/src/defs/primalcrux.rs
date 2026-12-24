use crate::helpers::*;
use crate::ids::PRIMALCRUX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Primalcrux: Trample
// Chroma — This creature's power and toughness are each equal to the number of green mana symbols in the mana costs of permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMALCRUX,
        "Primalcrux",
        "{G}{G}{G}{G}{G}{G}",
        &["Elemental"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: chroma_of_your_permanents(Color::Green),
            toughness: chroma_of_your_permanents(Color::Green),
        },
    ))
}
