use crate::ids::GUARDIANS_OF_AKRASA;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Guardians of Akrasa: Defender (This creature can't attack.)
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIANS_OF_AKRASA,
        "Guardians of Akrasa",
        "{2}{W}",
        &["Human", "Soldier"],
        0,
        4,
    )
    .with_keywords(&[Defender])
    .with_ability(Ability::exalted())
}
