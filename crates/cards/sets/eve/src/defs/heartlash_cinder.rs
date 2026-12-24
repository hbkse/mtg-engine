use crate::helpers::*;
use crate::ids::HEARTLASH_CINDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;

// Heartlash Cinder: Haste
// Chroma — When this creature enters, it gets +X/+0 until end of turn, where X is the number of red mana symbols in the mana costs of permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTLASH_CINDER,
        "Heartlash Cinder",
        "{1}{R}",
        &["Elemental", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::This,
            power: chroma_of_your_permanents(Color::Red),
            toughness: Amount::Fixed(0),
        })
        .with_text("Chroma — When this creature enters, it gets +X/+0 until end of turn, where X is the number of red mana symbols in the mana costs of permanents you control."),
    )
}
