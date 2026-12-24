use crate::ids::AVEN_REEDSTALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Aven Reedstalker: Flash
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_REEDSTALKER,
        "Aven Reedstalker",
        "{3}{U}",
        &["Bird", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
}
