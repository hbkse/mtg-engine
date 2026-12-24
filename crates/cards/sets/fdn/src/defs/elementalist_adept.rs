use crate::ids::ELEMENTALIST_ADEPT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Elementalist Adept: Flash. Prowess.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELEMENTALIST_ADEPT,
        "Elementalist Adept",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::prowess())
}
