use crate::ids::ASSAULT_ZEPPELID;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Assault Zeppelid: Flying, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASSAULT_ZEPPELID,
        "Assault Zeppelid",
        "{2}{G}{U}",
        &["Beast"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
}
