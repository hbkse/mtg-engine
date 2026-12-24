use crate::ids::NOXIOUS_GROODION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Noxious Groodion: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOXIOUS_GROODION,
        "Noxious Groodion",
        "{2}{B}",
        &["Beast"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
}
