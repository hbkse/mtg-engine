use crate::helpers::*;
use crate::ids::ADEPT_WATERSHAPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Adept Watershaper: Other tapped creatures you control have indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADEPT_WATERSHAPER,
        "Adept Watershaper",
        "{2}{W}",
        &["Merfolk", "Cleric"],
        3,
        4,
    )
    .with_ability(Ability::grant(
        creatures_you_control().tapped(true).other(),
        Keyword::Indestructible,
    ))
}
