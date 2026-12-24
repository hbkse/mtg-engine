use crate::ids::ZEPHYRIM;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Vigilance},
};
use mtg_engine_core::card::CardDefinition;

// Zephyrim: Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Flying, vigilance
// Miracle {1}{W} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZEPHYRIM, "Zephyrim", "{3}{W}", &["Human", "Warrior"], 3, 3)
        .squad("{2}")
        .with_keywords(&[Flying, Vigilance])
        .with_ability(Ability::miracle("{1}{W}"))
}
