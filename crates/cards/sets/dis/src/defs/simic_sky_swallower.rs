use crate::ids::SIMIC_SKY_SWALLOWER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Simic Sky Swallower: Flying, trample
// Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMIC_SKY_SWALLOWER,
        "Simic Sky Swallower",
        "{5}{G}{U}",
        &["Leviathan"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample, Keyword::Shroud])
}
