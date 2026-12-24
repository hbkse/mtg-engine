use crate::ids::MONASTERY_SWIFTSPEAR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Monastery Swiftspear: Haste. Prowess.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONASTERY_SWIFTSPEAR,
        "Monastery Swiftspear",
        "{R}",
        &["Human", "Monk"],
        1,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::prowess())
}
