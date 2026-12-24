use crate::ids::EARTHSHAKING_SI;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Earthshaking Si: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTHSHAKING_SI,
        "Earthshaking Si",
        "{5}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
}
